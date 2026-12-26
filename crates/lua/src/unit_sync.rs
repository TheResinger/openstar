//! Keeping [`Units`] in step with the server: the world messages that create, change and remove units, applied as
//! the client's handlers apply them to its `CUnit`s.
//!
//! Each handler cites the client function it mirrors. Only the state the `Unit` methods read is kept, and the Apollo
//! events the handlers fire are queued ([`crate::ui_event`]); animation and the rest belong to their own systems.

use openstar_rules::creature::effective_level;
use openstar_rules::death::{death_sequence, is_mortal, UI_FLAG_LIES_DEAD};
use openstar_rules::unit::prop::RESOURCE_MAX;
use openstar_rules::unit::PROPERTY_COUNT;
use openstar_rules::{CombatUnit, UnitProperties};
use openstar_wire::{
    AnyMessage, RegisterUnitEntries88Body, RegisterUnitKindBody, RegisterUnitVariant108, RegisterUnitVariantE8,
    RegisterWorldUnit,
};

use crate::activation::UI_FLAG_UNTARGETABLE;
use crate::cast::CombatEvent;
use crate::ui_event::EventArg;
use crate::unit::{stat, UnitState, Units};

/// `PlayerHealth.flags`: the health is lost for want of breath.
const HEALTH_SUFFOCATES: u32 = 0x200;

impl Units {
    /// Applies `msg` if it is a unit, spell or combat message; returns whether it was one. The Apollo events the
    /// client fires for it are queued for [`Units::drain_ui_events`].
    pub fn apply(&self, msg: &AnyMessage) -> bool {
        let first = self.events.borrow().len();
        let level = self.communicator_player_level();
        let handled = self.apply_message(msg);
        if handled && !matches!(msg, AnyMessage::UnitCommands(_)) {
            self.note_screen_effects();
        }
        // The units' activation rows (`crate::activation`) follow anything but the units' movement.
        if !matches!(msg, AnyMessage::UnitCommands(_)) {
            self.activations_changed();
        }
        // FUN_14043b4a0: the communicator's level scan, when the message changed the player's level.
        let new_level = self.communicator_player_level();
        if level.is_some() && new_level.is_some() && level != new_level {
            self.communicator_level_changed();
        }
        let new: Vec<CombatEvent> = self.events.borrow().get(first..).map(<[_]>::to_vec).unwrap_or_default();
        self.queue_for(&new);
        handled
    }

    fn apply_message(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::CombatLog(m) => self.apply_combat_log(m),
            AnyMessage::RegisterWorldUnit(m) => {
                self.login_data_ends();
                self.register(m);
            }
            // FUN_1403d98f0: an unknown id is ignored.
            AnyMessage::UnitDestroy(m) => {
                self.remove(m.unit_id);
                self.loot_owner_gone(m.unit_id);
            }
            AnyMessage::UnitStealth(m) => self.unit_stealth(m.unit_id, m.stealthed),
            AnyMessage::UnitMiniMapMarkerChanged(m) => self.minimap_marker_changed(m),
            AnyMessage::UnitVisibility(m) => self.unit_visibility(m),
            AnyMessage::VehiclePassengerAdded(m) => self.vehicle_passenger_added(m),
            AnyMessage::VehiclePassengerRemoved(m) => self.vehicle_passenger_removed(m),
            AnyMessage::UnitMountLink(m) => self.unit_mount_link(m),
            // FUN_1403da360 -> FUN_140466a90 per entry; an id past the table stops the rest of the list.
            AnyMessage::UnitProperties(m) => {
                self.update(m.unit_id, |u| {
                    for p in &m.properties {
                        if u32::from(p.property) >= PROPERTY_COUNT {
                            log::warn!("UnitProperties: property {} out of range", p.property);
                            break;
                        }
                        u.props.set(p.property.into(), p.value);
                        u.prop_bases.insert(p.property.into(), p.base_value);
                    }
                });
                if Some(m.unit_id) == self.player() {
                    self.request_event(crate::ui_throttle::Throttled::PersonaUpdateCharacterStats);
                }
            }
            // FUN_1403da270: not for the local player, whose health comes in 0x092F.
            AnyMessage::UnitHealth(m) => {
                if Some(m.unit_id) != self.player() {
                    self.update(m.unit_id, |u| u.health = m.health);
                    if m.dead_at_zero && m.health == 0 {
                        self.mark_dead(m.unit_id, true);
                    }
                }
            }
            // FUN_1403dede0.
            AnyMessage::UnitDisplayFlags(m) => {
                self.update(m.unit_id, |u| set_ui_flags(u, m.flags_28));
                if m.flags_28 & UI_FLAG_UNTARGETABLE != 0 && m.unit_id != 0 && self.player_target() == m.unit_id {
                    self.target_unit(0);
                }
            }
            // FUN_1403da0b0: only for the local player.
            AnyMessage::PlayerHealth(m) => {
                if Some(m.unit_id) == self.player() {
                    let mut most = 0;
                    self.update(m.unit_id, |u| {
                        u.health = m.health;
                        most = u.max_health();
                    });
                    // Out of breath: the breath bar flashes. PROVISIONAL: the damage floater that goes with it (of type 7) is
                    // not shown.
                    if m.flags & HEALTH_SUFFOCATES != 0 {
                        let left = f64::from(m.health) / f64::from(most.max(1));
                        self.fire("Breath_FlashEvent", vec![EventArg::Float(left)]);
                    }
                }
            }
            // Both go to FUN_1403d9a60, the integer one with 0.0 as the float and the float one with 0 as the
            // integer, so a stat sent in the wrong message sets its slot to zero there too.
            AnyMessage::UnitStatInteger(m) => {
                self.stat_changed(m.unit_id, m.stat, m.value, 0.0);
            }
            AnyMessage::UnitStatFloat(m) => {
                self.stat_changed(m.unit_id, m.stat, 0, m.value);
            }
            // World dispatcher case 0x1403ed56a: stats past 26 are ignored.
            AnyMessage::UnitStatMax(m) => {
                self.update(m.unit_id, |u| {
                    if let Some(slot) = u.stat_max.get_mut(m.stat as usize) {
                        *slot = (m.base_value, m.value);
                    }
                });
            }
            // FUN_14045c500: `unit + 0x2ac`.
            AnyMessage::UnitCombatState(m) => {
                let known = self.update(m.unit_id, |u| {
                    u.in_combat = m.in_combat;
                    // Leaving combat wipes the aggro map (FUN_140008410(unit + 0x148), spec 0x0908).
                    if !m.in_combat {
                        u.aggro.clear();
                    }
                });
                // FUN_14042e120: `UnitEnteredCombat("Ub")`, and `EnteredCombat` when the local player enters.
                // PROVISIONAL: fired for every message, not only on a change.
                if known {
                    self.fire("UnitEnteredCombat", vec![EventArg::Unit(m.unit_id), EventArg::Bool(m.in_combat)]);
                    if m.in_combat && Some(m.unit_id) == self.player() {
                        self.fire("EnteredCombat", Vec::new());
                    }
                }
            }
            AnyMessage::UnitDeathState(m) => self.death_state_changed(m),
            // `unit + 0x1b8` (0x093C).
            AnyMessage::UnitPostureStateUpdate(m) => {
                self.update(m.unit_id, |u| u.posture = m.state_enum.into());
            }
            // `FUN_1403ddc60`: `unit + 0x15a8`, then `UnitPvpFlagsChanged(unit)`.
            // For the local player an update that clears bit 0 also ends the unflag countdown (`world + 0x6de8`).
            AnyMessage::UnitPvpFlagsUpdate(m) => {
                if self.update(m.unit_id, |u| u.pvp_flags = m.pvp_flags.into()) {
                    if self.player() == Some(m.unit_id) && u32::from(m.pvp_flags) & crate::zone::PVP_FLAGGED == 0 {
                        self.pvp_cooldown_until.set(0);
                    }
                    self.fire("UnitPvpFlagsChanged", vec![EventArg::Unit(m.unit_id)]);
                }
            }
            AnyMessage::PvpFlagCooldownSet(m) => self.pvp_cooldown_set(Some(m.cooldown_ms)),
            AnyMessage::PvpFlagCooldownClear(_) => self.pvp_cooldown_set(None),
            AnyMessage::InteractionClose(m) => self.interaction_closed(m.unit_id),
            AnyMessage::VendorItems(m) => self.vendor_items(m),
            // World dispatcher cases 0x1403ef16f and 0x1403ef0ab: the second is for the unit it names.
            AnyMessage::GenericError(m) => self.generic_error(m.error.into()),
            AnyMessage::GenericErrorForUnit(m) => {
                if self.player() == Some(m.unit_id) {
                    self.generic_error(m.error.into());
                }
            }
            AnyMessage::TutorialPopup(m) => self.show_tutorial(m.tutorial_page_id),
            AnyMessage::DialogStart(m) => self.dialog_start(m),
            AnyMessage::DialogEnd(_) => self.dialog_ended(),
            AnyMessage::DuelRequest(m) => self.duel_request(m),
            AnyMessage::DuelAccepted(m) => self.duel_accepted(m),
            AnyMessage::DuelBegin(m) => self.duel_begin(m),
            AnyMessage::DuelFinished(m) => self.duel_finished(m),
            AnyMessage::DuelLeftArea(_) => self.duel_left_area(),
            AnyMessage::DuelCancelWarning(_) => self.fire("DuelCancelWarning", Vec::new()),
            AnyMessage::PetSpawned(m) => self.pet_spawned(m),
            AnyMessage::PetDespawned(m) => self.pet_despawned(m),
            AnyMessage::PetStanceChanged(m) => self.pet_stance_changed(m),
            AnyMessage::PathInitialization(m) => self.path_initialized(m),
            AnyMessage::PathXp(m) => self.path_xp(m),
            AnyMessage::PathUnlockResult(m) => self.path_unlock_result(m),
            AnyMessage::PathChangeResult(m) => self.path_change_result(m),
            AnyMessage::PathRefresh(_) => self.path_refresh(),
            AnyMessage::ScanBotState(m) => self.scan_bot_state(m),
            AnyMessage::PetCustomizationSnapshot(m) => self.pet_customization_snapshot(m),
            AnyMessage::PetCustomizationUpdate(m) => self.pet_customization_update(m),
            AnyMessage::PetFlairUnlocked(m) => self.pet_flair_unlocked(u32::from(m.flair_id)),
            AnyMessage::PetFlairCleared(_) => self.pet_flairs_cleared(),
            AnyMessage::P2PTradeInvite(m) => self.trade_invite(m.initiator_unit_id),
            AnyMessage::P2PTradeResult(m) => self.trade_result(m.result_code, m.cancel_trade),
            AnyMessage::P2PTradeItemAdded(m) => self.trade_item_added(m),
            AnyMessage::P2PTradeItemRemoved(m) => self.trade_item_removed(m.item_unique_id),
            AnyMessage::P2PTradeMoneyChange(m) => self.trade_money_change(m.unit_id, m.amount),
            AnyMessage::MailList(_) | AnyMessage::MailRemoved(_) => {
                self.apply_mail(msg);
            }
            AnyMessage::PvpLeaderboardData(_) => {
                self.apply_leaderboard(msg);
            }
            AnyMessage::PathEpisodeSnapshot(m) => self.path_episode_snapshot(m),
            AnyMessage::PathSetCurrentEpisode(m) => self.path_set_current_episode(m),
            AnyMessage::PathMissionUpdate(m) => self.path_mission_update(m),
            AnyMessage::SoldierHoldoutStatus(m) => self.soldier_holdout_status(m),
            AnyMessage::SoldierHoldoutNextWave(m) => self.soldier_holdout_next_wave(m),
            AnyMessage::SoldierHoldoutEnd(m) => self.soldier_holdout_end(m),
            AnyMessage::SoldierHoldoutUnitAdd(m) => self.soldier_holdout_unit_add(m),
            AnyMessage::SoldierHoldoutUnitRemove(m) => self.soldier_holdout_unit_remove(m),
            AnyMessage::SoldierBuildCredits(m) => self.soldier_build_credits(m),
            AnyMessage::SoldierBuildOpen(m) => self.soldier_build_open(m),
            AnyMessage::SettlerDepotOpen(m) => self.settler_depot_open(m),
            AnyMessage::ExperimentationOpen(m) => self.experimentation_open(m),
            AnyMessage::SoldierTowerBuilt(m) => self.soldier_tower_built(m),
            AnyMessage::SoldierHoldoutDeath(m) => self.soldier_holdout_death(m),
            AnyMessage::RewardRotationsUpdate(_)
            | AnyMessage::RewardRotationGrantsSnapshot(_)
            | AnyMessage::RewardRotationGrantAdd(_)
            | AnyMessage::RewardRotationGrantUpdate(_)
            | AnyMessage::RewardRotationGrantRemove(_) => {
                self.apply_reward_rotation(msg);
            }
            AnyMessage::SettlerHubValues(m) => self.settler_hub_values_received(m),
            AnyMessage::SettlerInfrastructureUpdate(m) => self.settler_infrastructure_update(m),
            AnyMessage::SettlerInfrastructureStarted(_) => self.settler_infrastructure_started(),
            AnyMessage::QuestInit(m) => self.quest_init(m),
            AnyMessage::QuestState(m) => {
                self.quest_state_message(m);
            }
            AnyMessage::QuestObjectiveLocationUpdate(m) => self.quest_objective_moved(m),
            // `FUN_1403dc280`: `unit + 0x35f8`, not for the local player.
            AnyMessage::UnitAuxiliaryValueUpdate(m) => {
                if Some(m.unit_id) != self.player() {
                    self.update(m.unit_id, |u| u.checklist_index = m.reward_state_index);
                }
            }
            // FUN_1405fb830: the counter, then FUN_14043b4e0.
            AnyMessage::QuestObjectiveProgress(m) => {
                self.quest_objective_progress(m);
                self.withdraw_unoffered_callbacks();
                self.communicator_quest_changed(u32::from(m.quest_id));
            }
            AnyMessage::CommunicatorMessage(m) => self.communicator_message(m),
            AnyMessage::CommunicatorText(m) => self.communicator_text(m),
            AnyMessage::ContextSpellShortcut(m) => self.context_spell_shortcut(m),
            AnyMessage::UnitPath(m) => self.unit_path(m),
            AnyMessage::AccountTier(m) => self.account_tier(m),
            AnyMessage::GroupJoined(m) => self.group_joined(m),
            AnyMessage::MatchJoined(m) => self.match_joined(m),
            AnyMessage::PvpRatingSnapshot(m) => self.pvp_rating_snapshot(m),
            AnyMessage::PvpRatingUpdate(m) => self.pvp_rating_update(m),
            AnyMessage::MatchEntered(m) => self.match_entered(m),
            AnyMessage::MatchExited(_) => self.match_exited(),
            AnyMessage::MatchFinished(_) => self.match_finished(),
            AnyMessage::PvpDeathmatchPoolUpdate(m) => self.deathmatch_pool_update(m),
            AnyMessage::MatchLeft(_) => self.match_left(),
            AnyMessage::QueueState(m) => self.queue_state(m),
            AnyMessage::CharacterFlagsUpdate(m) => self.character_flags_update(m),
            AnyMessage::BindPointSet(m) => self.bind_point.set(u32::from(m.bind_point_id)),
            AnyMessage::KeyBindingSetData(m) => self.key_set_delivered(m),
            AnyMessage::QueueJoined(m) => self.queue_joined(m),
            AnyMessage::QueueResult(m) => self.queue_result(m),
            AnyMessage::MatchReady(m) => self.match_ready(m),
            AnyMessage::MatchReadyInProgress(m) => self.match_ready_in_progress(m),
            AnyMessage::PendingMemberUpdate(m) => self.pending_member_update(m),
            AnyMessage::MatchReadyCancel(_) => self.match_ready_cancel(),
            AnyMessage::MatchVoteSurrenderBegin(_) => self.vote_surrender_begin(),
            AnyMessage::MatchVoteSurrenderEnd(_) => self.vote_surrender_end(),
            AnyMessage::MatchVoteSurrenderResult(m) => self.vote_surrender_result(m),
            AnyMessage::MatchLookingForReplacements(_) => self.looking_for_replacements(),
            AnyMessage::MatchStoppedLookingForReplacements(_) => self.stopped_looking_for_replacements(),
            AnyMessage::MatchVoteKickBegin(m) => self.vote_kick_begin(m),
            AnyMessage::MatchVoteKickCanceled(_)
            | AnyMessage::MatchVoteKickFailed(_)
            | AnyMessage::MatchVoteKickSucceeded(_) => self.vote_kick_end(),
            AnyMessage::WarplotBattleStateUpdate(m) => self.warplot_battle_state(m),
            AnyMessage::MatchingPenaltyUpdate(m) => self.matching_penalty_update(m),
            AnyMessage::GroupMemberMatchPenalties(m) => self.group_member_match_penalties(m),
            AnyMessage::PublicEventJoin(m) => self.public_event_join(m),
            AnyMessage::PublicEventLeave(m) => self.public_event_leave(m),
            AnyMessage::PublicEventEnd(m) => self.public_event_end(m),
            AnyMessage::PublicEventObjectiveSnapshot(m) => self.public_event_objective(&m.objective),
            AnyMessage::PublicEventObjectiveStateUpdate(m) => self.public_event_objective_state(m),
            AnyMessage::PublicEventTimerUpdate(m) => self.public_event_timer(m),
            AnyMessage::PublicEventTeamChange(m) => self.public_event_team(m),
            AnyMessage::PublicEventUnitSnapshot(m) => self.public_event_unit(m),
            AnyMessage::PublicEventUnitDelta(m) => self.public_event_unit_delta(m),
            AnyMessage::ActivePublicEventState(m) => self.active_public_event_state(m),
            AnyMessage::PublicEventVoteStart(m) => self.public_event_vote_start(m),
            AnyMessage::PublicEventVoteSync(m) => self.public_event_vote_sync(m),
            AnyMessage::PublicEventVoteTallied(m) => self.public_event_vote_tallied(m),
            AnyMessage::PublicEventVoteEnd(m) => self.public_event_vote_end(m),
            AnyMessage::GroupLeft(m) => self.group_left(m),
            AnyMessage::GroupMemberAdded(m) => self.group_member_added(m),
            AnyMessage::GroupMemberRemoved(m) => self.group_member_removed(m),
            AnyMessage::GroupLeaderChanged(m) => self.group_leader_changed(m),
            AnyMessage::GroupFlagsChanged(m) => self.group_flags_changed(m),
            AnyMessage::GroupMaxSizeChanged(m) => self.group_max_size_changed(m),
            AnyMessage::GroupInstanceDifficultyChanged(m) => self.group_difficulty_changed(m),
            AnyMessage::GroupLootRulesChanged(m) => self.group_loot_rules_changed(m),
            AnyMessage::GroupReadyCheckStarted(m) => self.group_ready_check_started(m),
            AnyMessage::GroupTargetMarkerSet(m) => self.group_target_marker_set(m),
            AnyMessage::GroupInvited(m) => self.group_invited(m),
            AnyMessage::GroupInviteResult(m) => self.group_invite_result(m),
            AnyMessage::GroupJoinRequested(m) => self.group_join_requested(m),
            AnyMessage::GroupReferral(m) => self.group_referral(m),
            AnyMessage::GroupRequestResult(m) => self.group_request_result(m),
            AnyMessage::GroupMemberStats(m) => self.group_member_stats(m),
            AnyMessage::GroupMemberPlace(m) => self.group_member_place(m),
            AnyMessage::GroupMemberPrimeLevels(m) => self.group_member_prime_levels(m),
            // 0x0171 (dispatcher 0x1403ef129): `world + 0x674c` / `+ 0x6750`.
            AnyMessage::PlayerPhaseMasks(m) => self.phase_masks.set((m.player_phase_mask, m.visible_phase_mask)),
            AnyMessage::WorldSettings(m) => self.world_settings(m),
            AnyMessage::LeaveWorld(m) => self.leave_world(m),
            AnyMessage::ServerTimeOfDay(m) => self.server_time_of_day(m),
            AnyMessage::PlayerPrimeLevels(m) => self.set_prime_levels(m),
            AnyMessage::StanceChanged(m) => self.stance_changed(m.stance_index),
            AnyMessage::PendingWorldRemovalWarning(m) => self.pending_world_removal(m),
            AnyMessage::InstanceSettingsDialog(m) => self.instance_settings_dialog(m),
            AnyMessage::OwnedCommodityOrders(m) => self.owned_commodity_orders(&m.orders),
            AnyMessage::ReputationChange(m) => self.reputation_change(m),
            AnyMessage::InstanceResetSingleResult(m) => self.instance_reset_result(m.succeeded),
            AnyMessage::InstanceResetError(_) => self.instance_reset_result(false),
            AnyMessage::CancelPendingWorldRemoval0687(_) | AnyMessage::CancelPendingWorldRemoval0688(_) => {
                self.cancel_world_removal()
            }
            other if self.apply_chat(other) => {}
            other if self.apply_account_inventory(other, true) => {}
            other if self.apply_entitlement(other, true) => {}
            other if self.apply_unlocks(other) => {}
            other if self.apply_spell_threshold(other) => {}
            other => return self.apply_spell(other),
        }
        true
    }

    /// 0x0262 (`FUN_1403d9760` -> `FUN_140456960`): the server's stats first (`FUN_140458140`), then the unit's
    /// base properties (`FUN_1404584b0`: synthesized from its `Creature2` row at its effective level, or the
    /// defaults), then the server's property overrides, and `UnitCreated` at the end (`FUN_140456880`, `0x140457f6e`).
    /// A unit already known under the id is replaced without the event, where the client drops the message
    /// (`FUN_1403d9760`).
    fn register(&self, m: &RegisterWorldUnit) {
        if self.is_loot_unit(m.unit_id) {
            // FUN_1403d9760 passes over a unit it has. PROVISIONAL: any other is made anew here.
            return;
        }
        let mut u = UnitState::with_props(UnitProperties::zeroed());
        u.kind = m.kind_body_08.tag();
        u.creature_id = creature_id(&m.kind_body_08);
        // FUN_14045bcd0 at 0x1404578f0.
        u.tagger_unit_id = m.field_dc;
        u.tagger_group_id = m.field_e0;
        // `0x1404578c7`: packet `+0xd8` seeds the faction at `unit + 0x110` (spec/protocol/0x0262).
        u.initial_faction = m.field_d8.into();
        // Then `+0xd4` to FUN_14045ab70: a faction object exists only for a `Faction2` row (FUN_140716fa0).
        let known = |f: u32| self.factions.as_ref().is_some_and(|t| t.has(f));
        u.faction = [m.field_d4.into(), u.initial_faction].into_iter().find(|&f| known(f)).unwrap_or(0);
        u.owner = owner(&m.kind_body_08);
        u.unit_vehicle = crate::vehicle::unit_vehicle(&m.kind_body_08);
        // `unit_flags_80 & 4` with `variant_e8`'s prerequisite: a vendor (`crate::activation`).
        let prerequisite = match &m.variant_e8 {
            RegisterUnitVariantE8::Tag1(t) => t.vendor_prerequisite,
            _ => 0,
        };
        u.vendor = (m.unit_flags_80 & 0x4 != 0).then_some(prerequisite);
        // `unit_flags_80 & 0x10`: in stealth from the start (`FUN_14047dcf0` through vtable `+0xb0`).
        u.stealthed = m.unit_flags_80 & 0x10 != 0;
        u.checklist_index = checklist_index(&m.kind_body_08);
        // `0x14045787b`: `unit + 0x360c`.
        u.minimap_marker = m.field_114.into();
        register_stats(&mut u, m);
        // 0x140457bc5: no health at the spawn is a corpse. `0x140457ca2`: so it looks with the flag, too.
        let no_health = u.health == 0;
        set_dead(&mut u, no_health);
        let ui_flags = self.creatures.as_ref().and_then(|c| c.ui_flags(u.creature_id)).unwrap_or(0);
        set_ui_flags(&mut u, ui_flags);
        self.set_identity(&mut u, &m.kind_body_08);
        u.props = self.base_props(u.creature_id, u.kind, effective_level(u.level, u.scaled_level));
        // FUN_1400961d0 entries, applied by FUN_140466a90 after the base values.
        for p in &m.entries_a8 {
            if u32::from(p.property) < PROPERTY_COUNT {
                u.props.set(p.property.into(), p.value);
                u.prop_bases.insert(p.property.into(), p.base);
            }
        }
        let known = self.get(m.unit_id).is_some();
        self.leave_cluster(m.unit_id);
        self.insert(m.unit_id, u);
        if self.is_loot_unit(m.unit_id) {
            log::debug!(target: "loot", "{m:?}");
            self.server_loot_unit(m.unit_id);
        }
        // 0x140457ea9: `variant_108` tag 1's 32-bit value is the cluster id.
        if let RegisterUnitVariant108::Tag1(t) = &m.variant_108 {
            self.set_cluster(m.unit_id, t.value_0);
            // 0x140457ec1.
            self.update(m.unit_id, |u| u.cluster_group = t.value_1);
        }
        self.seat_registered(m);
        if !known {
            self.unit_created(m.unit_id);
        }
    }
}

impl Units {
    /// `FUN_1403d9a60`: sets a stat of 0x0938 / 0x0935 and fires what the client fires for its own player:
    /// `SprintEnergyUpdated` (stat 2) and `DashEnergyUpdated` (stat 9) with the amount and its maximum, and
    /// `UI_EffectiveLevelChanged` with the scaled level (all in `FUN_140429cb0`), and `PlayerLevelChange`
    /// ([`Units::level_changed`]).
    fn stat_changed(&self, id: u32, s: u8, int: u32, float: f32) {
        let mut old_level = 0;
        let known = self.update(id, |u| {
            old_level = u.level;
            set_stat(u, s, int, float);
        });
        if !known || Some(id) != self.player() {
            return;
        }
        let energy = |i: usize| {
            let (now, max) =
                self.get(id).map_or((0.0, 0.0), |u| (u.resources[i], u.props.get(RESOURCE_MAX[i])));
            vec![EventArg::Int(i64::from(now as i32)), EventArg::Int(i64::from(max as i32))]
        };
        match s {
            2 => self.fire("SprintEnergyUpdated", energy(0)),
            9 => self.fire("DashEnergyUpdated", energy(7)),
            stat::SCALED_LEVEL => self.fire("UI_EffectiveLevelChanged", vec![EventArg::Int(int.into())]),
            stat::LEVEL => self.level_changed(old_level, int),
            // `FUN_140466490`: the server says how much is left, and the client's own most is 100 (vtable `+0x60`).
            stat::BREATH => self.fire("BreathChanged", vec![EventArg::Int(float as i64), EventArg::Float(100.0)]),
            _ => {}
        }
    }

    /// The sequence unit `id` died with and lies in (`unit + 0x1348`), in locomotion `mode`; `None` while it stands.
    pub fn death_pose(&self, id: u32, mode: u32) -> Option<u16> {
        let u = self.get(id)?;
        let down = u.dead || u.ui_flags & UI_FLAG_LIES_DEAD != 0;
        down.then(|| death_sequence(u.kind, u.posture, mode, u.cluster != 0))
    }

    /// `FUN_14045ec90`: marks unit `id` dead or alive, which lets go of a target that died ([`Units::target_died`]).
    /// Returns whether it changed.
    fn mark_dead(&self, id: u32, dead: bool) -> bool {
        let mut changed = false;
        self.update(id, |u| {
            let was = u.dead;
            set_dead(u, dead);
            changed = was != u.dead;
        });
        if changed && dead {
            self.target_died(id);
        }
        changed
    }

    /// 0x088C (`FUN_1403db870` -> `FUN_14045e740` -> `FUN_14045ec90`): the unit's dead flag. For the local player
    /// dying is the combat-log record 0x16 and coming back 0x17 with the camera given back to the player and the target
    /// let go, and a non-zero `revive_health` (`unknown_c`) becomes its health (the controlled unit's vtable + 0x50,
    /// `0x1404602e0`: `unit + 0x40`). PROVISIONAL: the handler tests `unit + 0xd50` there, taken to be the
    /// local-player mark; the setter's own guard (`unit + 0x28 & 0x100`) is not tracked. The records are pushed
    /// when the flag changes, as a repeated message has nothing to log.
    fn death_state_changed(&self, m: &openstar_wire::UnitDeathState) {
        let ours = Some(m.unit_id) == self.player();
        if self.get(m.unit_id).is_none() {
            return;
        }
        let changed = self.mark_dead(m.unit_id, m.dead);
        if !ours {
            return;
        }
        if !m.dead {
            if m.unknown_c != 0 {
                self.update(m.unit_id, |u| u.health = m.unknown_c);
            }
            self.death.borrow_mut().camera_unit = None;
            self.target_unit(0);
        }
        if changed {
            let event = if m.dead {
                CombatEvent::Died { unit: m.unit_id }
            } else {
                CombatEvent::Resurrected { unit: m.unit_id, health: (m.unknown_c != 0).then_some(m.unknown_c) }
            };
            self.events.borrow_mut().push(event);
        }
    }
}

/// The `Creature2` id of a 0x0262 kind body (`FUN_140456960`'s `param_2[2]`): every kind that carries one; players,
/// plugs and the kinds without a body have none.
/// `unit + 0x2b0` as FUN_140456960 sets it from the kind body: the owner of a mount (kind 7) or scanbot (kind 24).
fn owner(body: &RegisterUnitKindBody) -> u32 {
    match body {
        RegisterUnitKindBody::Mount(m) => m.owner_unit_id,
        RegisterUnitKindBody::ScanBot(b) => b.owner_unit_id,
        _ => 0,
    }
}

/// `unit + 0x35f8`: which of a checklist's units it is, -1 for none and for the kinds without one.
fn checklist_index(body: &RegisterUnitKindBody) -> i32 {
    use RegisterUnitKindBody as K;
    match body {
        K::NonPlayer(c) | K::Collectible(c) | K::Simple(c) | K::Platform(c) | K::Turret(c)
        | K::SimpleCollidable(c) => c.quest_objective_index.into(),
        _ => -1,
    }
}

/// The `Creature2` row a 0x0262 kind body names, 0 for a kind without one.
pub fn creature_id(body: &RegisterUnitKindBody) -> u32 {
    use RegisterUnitKindBody as K;
    match body {
        K::NonPlayer(c) | K::Collectible(c) | K::Simple(c) | K::Platform(c) | K::Turret(c)
        | K::SimpleCollidable(c) => c.creature_record_id,
        K::Chest(r) | K::Destructible(r) | K::Door(r) | K::Harvest(r) | K::Corpse(r) | K::Mailbox(r)
        | K::BindPoint(r) | K::DestructibleDoor(r) => r.creature_record_id,
        K::Vehicle(v) | K::Taxi(v) => v.creature_record_id,
        K::Mount(m) => m.creature_record_id,
        K::InstancePortal(p) => p.creature_record_id,
        K::PinataLoot(p) => p.creature_record_id,
        K::ScanBot(b) => b.creature_record_id,
        _ => 0,
    }
}

/// The 0x0262 stat list (`FUN_140458140`). Tags 0 and 2 carry an integer, tag 1 a raw 32-bit value the float slots
/// take as it is; a stat reads the other tag's value as 0.
fn register_stats(u: &mut UnitState, m: &RegisterWorldUnit) {
    for e in &m.entries_88 {
        let (int, raw) = match &e.body {
            RegisterUnitEntries88Body::Tag0(b) => (b.value_0, 0),
            RegisterUnitEntries88Body::Tag1(b) => (0, b.value_0),
            RegisterUnitEntries88Body::Tag2(b) => (b.value_0, 0),
        };
        let float = f32::from_bits(raw);
        match e.stat {
            stat::HEALTH => u.health = int,
            stat::FOCUS => u.focus = float,
            s @ 2..=9 => u.resources[usize::from(s - 2)] = float,
            stat::LEVEL => u.level = int,
            stat::SCALED_LEVEL => u.scaled_level = int,
            stat::POSTURE => u.posture = int,
            stat::SHIELD => u.shield = int,
            stat::INTERRUPT_ARMOR => u.interrupt_armor = int as i32,
            stat::ABSORPTION => u.absorption = int,
            s @ 23..=25 => u.resources[usize::from(s - 15)] = float,
            stat::SHEATHED => u.told_sheathed(int != 0),
            // 13 (current posture only), 14 (a timer), 19 (`unit + 0x44`): not kept.
            13 | 14 | 19 => {}
            s => log::debug!("RegisterWorldUnit {}: stat {s} not handled by the client", m.unit_id),
        }
    }
}

/// `FUN_1403d9a60`: one stat of 0x0938 / 0x0935.
fn set_stat(u: &mut UnitState, s: u8, int: u32, float: f32) {
    match s {
        stat::FOCUS => u.focus = float,
        2..=9 => u.resources[usize::from(s - 2)] = float,
        23..=25 => u.resources[usize::from(s - 15)] = float,
        stat::LEVEL => u.level = int,
        stat::SCALED_LEVEL => u.scaled_level = int,
        // vtable + 0x80 (FUN_140482210): `unit + 0x48`.
        stat::SHIELD => u.shield = int,
        // Clamped to the unit's maximum; a negative value stores 0, and an unbreakable unit (maximum -1) keeps
        // its value.
        stat::INTERRUPT_ARMOR => {
            let max = u.interrupt_armor_max();
            if max != -1 {
                let v = int as i32;
                u.interrupt_armor = if v < 0 { 0 } else { v.min(max) };
            }
        }
        // vtable + 0x98 (`unit + 0x4c`).
        stat::ABSORPTION => u.absorption = int,
        stat::HEALING_ABSORPTION => u.healing_absorption = int,
        // FUN_140470650(unit, value, 0).
        stat::SHEATHED => u.told_sheathed(int != 0),
        // 17 (`unit + 0x138`), 19 (breath, vtable + 0x68) and the rest: not kept.
        _ => {}
    }
}

/// `unit + 0x28`: turning the lies-dead flag on takes the unit's health and resources (`FUN_1403dede0`, and
/// `0x140457ca2` at the spawn).
fn set_ui_flags(u: &mut UnitState, flags: u32) {
    if flags & !u.ui_flags & UI_FLAG_LIES_DEAD != 0 {
        u.health = 0;
        u.resources = Default::default();
    }
    u.ui_flags = flags;
}

/// `FUN_14045ec90`: `unit + 0x250`; some kinds are never marked dead.
fn set_dead(u: &mut UnitState, dead: bool) {
    if dead && !is_mortal(u.kind) {
        return;
    }
    u.dead = dead;
}
