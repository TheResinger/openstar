// @generated from the protocol specs in spec/ -- do not edit.
// Provenance: the spec files and client functions cited on each item.

use crate::bits::{BitReader, BitWriter};
use crate::error::{DecodeError, EncodeError};
use crate::frame;
use crate::{Message, Wire};
use super::messages::*;
use super::ext_messages::*;

/// Every generated message, for decoding by opcode.
#[derive(Debug, Clone, PartialEq)]
pub enum AnyMessage {
    Ping(Ping),
    Pong(Pong),
    NoOp(NoOp),
    ServerHello(ServerHello),
    MaxCharacterLevelAchieved(MaxCharacterLevelAchieved),
    WorldEntered(WorldEntered),
    PetSpawned(PetSpawned),
    ActionBarPetCommand(ActionBarPetCommand),
    InboundPregameEnvelope(InboundPregameEnvelope),
    ItemTraders(ItemTraders),
    LogoutUpdate(LogoutUpdate),
    CastIndexedAction(CastIndexedAction),
    ActivateTarget(ActivateTarget),
    ActivateUnit(ActivateUnit),
    CastTableSpell(CastTableSpell),
    CastAbilitySlot(CastAbilitySlot),
    CastAbilitySlotAtPosition(CastAbilitySlotAtPosition),
    CastSpell(CastSpell),
    WorldEntryPrepare(WorldEntryPrepare),
    AchievementList(AchievementList),
    AchievementUpdate(AchievementUpdate),
    ItemCreatedFloater(ItemCreatedFloater),
    RequestActionSetChanges(RequestActionSetChanges),
    ActionSetCacheClear(ActionSetCacheClear),
    ActivateUnitNoSpell(ActivateUnitNoSpell),
    BankQuickMoveRequest(BankQuickMoveRequest),
    FriendshipSetLock(FriendshipSetLock),
    BuybackItemAdded(BuybackItemAdded),
    VendorBuyback(VendorBuyback),
    BuybackItemList(BuybackItemList),
    BuybackItemRemoved(BuybackItemRemoved),
    VendorBuy(VendorBuy),
    LogoutRequest(LogoutRequest),
    LogoutConfirm(LogoutConfirm),
    DuelCancelWarning(DuelCancelWarning),
    StunBreakoutInput(StunBreakoutInput),
    StunBreakoutDirection(StunBreakoutDirection),
    ChallengeActionRequest(ChallengeActionRequest),
    ChallengeEventNotify(ChallengeEventNotify),
    ChallengeStateList(ChallengeStateList),
    SetResidencePrivacy(SetResidencePrivacy),
    CloseInstanceSettings(CloseInstanceSettings),
    ClientOptionFlags(ClientOptionFlags),
    PublicEventEnd(PublicEventEnd),
    ConvertResource(ConvertResource),
    CostumeUpdate(CostumeUpdate),
    CostumeList(CostumeList),
    CharacterCreateResult(CharacterCreateResult),
    LootCurrencyNotice(LootCurrencyNotice),
    Dash(Dash),
    ZoneCompletionSnapshot(ZoneCompletionSnapshot),
    ZoneCompletionUpdate(ZoneCompletionUpdate),
    ZoneCompletionJournalUpdate(ZoneCompletionJournalUpdate),
    HeldKeyReport(HeldKeyReport),
    TargetPlayerResurrectCast(TargetPlayerResurrectCast),
    CharacterDeleteResult(CharacterDeleteResult),
    CharacterDisabled(CharacterDisabled),
    DuelAccept(DuelAccept),
    DuelDecline(DuelDecline),
    DuelForfeit(DuelForfeit),
    DuelErrorNotify(DuelErrorNotify),
    DuelInitiate(DuelInitiate),
    ScanBotDismiss(ScanBotDismiss),
    WorldSettings(WorldSettings),
    WorldLoaded(WorldLoaded),
    PathNodeActivate(PathNodeActivate),
    PowerMapCollected(PowerMapCollected),
    PowerMapStarted(PowerMapStarted),
    PowerMapEntered(PowerMapEntered),
    PowerMapExited(PowerMapExited),
    PowerMapFailed(PowerMapFailed),
    PowerMapStartRequest(PowerMapStartRequest),
    PowerMapWaiting(PowerMapWaiting),
    FallReport(FallReport),
    BelowWorldReport(BelowWorldReport),
    CharacterFlagsUpdate(CharacterFlagsUpdate),
    TaxiTravel(TaxiTravel),
    GenericError(GenericError),
    HazardNotify(HazardNotify),
    HazardStateUpdate(HazardStateUpdate),
    HazardRegionMarkersUpdate(HazardRegionMarkersUpdate),
    HousingIdentifiers(HousingIdentifiers),
    GenericErrorForUnit(GenericErrorForUnit),
    ItemAdd(ItemAdd),
    PublicEventJoin(PublicEventJoin),
    PublicEventLeave(PublicEventLeave),
    DuelLeftArea(DuelLeftArea),
    CreateOptionList(CreateOptionList),
    CharacterList(CharacterList),
    LootBindCheck(LootBindCheck),
    MailDelete(MailDelete),
    MailMarkRead(MailMarkRead),
    MailPayCod(MailPayCod),
    MailReturn(MailReturn),
    MailTakeAll(MailTakeAll),
    MailTakeAttachment(MailTakeAttachment),
    MailTakeMoney(MailTakeMoney),
    MountUnlocked(MountUnlocked),
    ItemToSupplySatchel(ItemToSupplySatchel),
    PetCustomizationSnapshot(PetCustomizationSnapshot),
    PetCustomizationUpdate(PetCustomizationUpdate),
    PublicEventObjectiveSnapshot(PublicEventObjectiveSnapshot),
    PublicEventObjectiveStateUpdate(PublicEventObjectiveStateUpdate),
    PublicEventAuxValueUpdate(PublicEventAuxValueUpdate),
    PublicEventTimerUpdate(PublicEventTimerUpdate),
    PublicEventSelfStatsUpdate(PublicEventSelfStatsUpdate),
    PublicEventSingleStatUpdate(PublicEventSingleStatUpdate),
    RealmTransfer(RealmTransfer),
    ItemRemove(ItemRemove),
    ItemDeleteRequest(ItemDeleteRequest),
    AbilityItemRemove(AbilityItemRemove),
    CharacterRenameResult(CharacterRenameResult),
    VendorRepair(VendorRepair),
    CorpseLootInteractRequest(CorpseLootInteractRequest),
    LootRequest(LootRequest),
    RespecAmps(RespecAmps),
    AmpRespecResult(AmpRespecResult),
    InstanceResetError(InstanceResetError),
    InstanceResetSingleResult(InstanceResetSingleResult),
    ResurrectRequest(ResurrectRequest),
    CasterResurrectedPlayer(CasterResurrectedPlayer),
    KnockdownBreak(KnockdownBreak),
    LootRollChoice(LootRollChoice),
    ItemSalvageRequest(ItemSalvageRequest),
    ScanBotAction(ScanBotAction),
    CharacterSelectFail(CharacterSelectFail),
    SelectInstanceSettings(SelectInstanceSettings),
    InstanceSettingsDialog(InstanceSettingsDialog),
    VendorSell(VendorSell),
    VendorSellJunk(VendorSellJunk),
    MailSend(MailSend),
    AbilityPoints(AbilityPoints),
    ActionBarShortcutSet(ActionBarShortcutSet),
    ActionBarShortcutDynamic(ActionBarShortcutDynamic),
    ActionBarShortcutBar(ActionBarShortcutBar),
    BindPointSet(BindPointSet),
    SetIgnoreDuelRequests(SetIgnoreDuelRequests),
    SetSpec(SetSpec),
    SpecChanged(SpecChanged),
    ContextSpellShortcut(ContextSpellShortcut),
    SetWeaponSheathed(SetWeaponSheathed),
    TutorialPopup(TutorialPopup),
    AbilityUpdate(AbilityUpdate),
    ItemSplitRequest(ItemSplitRequest),
    ItemStackCount(ItemStackCount),
    ScanBotSummon(ScanBotSummon),
    ItemMoveRequest(ItemMoveRequest),
    ItemFromSupplySatchel(ItemFromSupplySatchel),
    TargetUnitChanged(TargetUnitChanged),
    TaxiNodeUnlocked(TaxiNodeUnlocked),
    TaxiNodesCleared(TaxiNodesCleared),
    TaxiNodeList(TaxiNodeList),
    UnitTitleUpdate(UnitTitleUpdate),
    CharacterTitleChange(CharacterTitleChange),
    CharacterTitleList(CharacterTitleList),
    P2PTradeAcceptInvite(P2PTradeAcceptInvite),
    P2PTradeAddItem(P2PTradeAddItem),
    P2PTradeItemAdded(P2PTradeItemAdded),
    P2PTradeCancel(P2PTradeCancel),
    P2PTradeCommitToggle(P2PTradeCommitToggle),
    P2PTradeDeclineInvite(P2PTradeDeclineInvite),
    P2PTradeInitiate(P2PTradeInitiate),
    P2PTradeInvite(P2PTradeInvite),
    P2PTradeRemoveItem(P2PTradeRemoveItem),
    P2PTradeItemRemoved(P2PTradeItemRemoved),
    P2PTradeResult(P2PTradeResult),
    P2PTradeSetMoney(P2PTradeSetMoney),
    P2PTradeMoneyChange(P2PTradeMoneyChange),
    SupplySatchelCount(SupplySatchelCount),
    AssignLocalPlayer(AssignLocalPlayer),
    ActionSet(ActionSet),
    StanceChanged(StanceChanged),
    AbilityBook(AbilityBook),
    AmpPowerUpdate(AmpPowerUpdate),
    CommitAmpSpec(CommitAmpSpec),
    AmpList(AmpList),
    ReputationChange(ReputationChange),
    ItemDurability(ItemDurability),
    PathXp(PathXp),
    ResurrectOptions(ResurrectOptions),
    ExperienceGained(ExperienceGained),
    LootVacuumRequest(LootVacuumRequest),
    DismountRequest(DismountRequest),
    VehicleBoardRequest(VehicleBoardRequest),
    PlayerControlState(PlayerControlState),
    MapZoneExploreBitmap(MapZoneExploreBitmap),
    ChatChannelAction(ChatChannelAction),
    ChatChannelMemberFlags(ChatChannelMemberFlags),
    ChatChannelJoinResult(ChatChannelJoinResult),
    ChatChannelJoined(ChatChannelJoined),
    ChatChannelLeft(ChatChannelLeft),
    ChatChannelMemberList(ChatChannelMemberList),
    ChatMessageAccepted(ChatMessageAccepted),
    ChatSend(ChatSend),
    ChatSystemTextId(ChatSystemTextId),
    ChatMessage(ChatMessage),
    ChatSystemText(ChatSystemText),
    ChatResult(ChatResult),
    ChatWhisperSend(ChatWhisperSend),
    ChatWhisperFailed(ChatWhisperFailed),
    ChatZoneChanged(ChatZoneChanged),
    CinematicStart(CinematicStart),
    CinematicActorAttach(CinematicActorAttach),
    CinematicAudioListener(CinematicAudioListener),
    CinematicCameraAttach(CinematicCameraAttach),
    CinematicCameraVector(CinematicCameraVector),
    CinematicCameraSpline(CinematicCameraSpline),
    CinematicCameraTransition(CinematicCameraTransition),
    CinematicCameraUnit(CinematicCameraUnit),
    CinematicCamera(CinematicCamera),
    CinematicWorldInput(CinematicWorldInput),
    CinematicFullScreenEffect(CinematicFullScreenEffect),
    CinematicClientMissile(CinematicClientMissile),
    CinematicVisualEffect(CinematicVisualEffect),
    CinematicActorDestroy(CinematicActorDestroy),
    CinematicActorDetach(CinematicActorDetach),
    CinematicExitRelease(CinematicExitRelease),
    CinematicActorVisibility(CinematicActorVisibility),
    CinematicGameCameraAngles(CinematicGameCameraAngles),
    CinematicHold(CinematicHold),
    CinematicFullScreenEffectEnd(CinematicFullScreenEffectEnd),
    CinematicClientMissileEnd(CinematicClientMissileEnd),
    CinematicVisualEffectEnd(CinematicVisualEffectEnd),
    CinematicTimelineOffset(CinematicTimelineOffset),
    CinematicScene(CinematicScene),
    CinematicActor(CinematicActor),
    CinematicStoryPanelHide(CinematicStoryPanelHide),
    CinematicText(CinematicText),
    CinematicAmbientEffects(CinematicAmbientEffects),
    CinematicImmediateAngles(CinematicImmediateAngles),
    CinematicEndNow(CinematicEndNow),
    CinematicLetterbox(CinematicLetterbox),
    CinematicActorSpline(CinematicActorSpline),
    CinematicActorAngle(CinematicActorAngle),
    CinematicActorMode(CinematicActorMode),
    CinematicBegin(CinematicBegin),
    ClaimPendingItemGroup(ClaimPendingItemGroup),
    InteractionClose(InteractionClose),
    PregameKeepAlive(PregameKeepAlive),
    EncryptedEnvelope(EncryptedEnvelope),
    CombatLog(CombatLog),
    CostumeSaveRequest(CostumeSaveRequest),
    SetActiveCostumeIndex(SetActiveCostumeIndex),
    CostumeSaveResult(CostumeSaveResult),
    CostumeItemUnlockSingleResult(CostumeItemUnlockSingleResult),
    CostumeUnlockedItemsSnapshot(CostumeUnlockedItemsSnapshot),
    CharacterCreate(CharacterCreate),
    PlainEnvelope(PlainEnvelope),
    CharacterInitialize(CharacterInitialize),
    RegisterWorldUnit(RegisterWorldUnit),
    AccountStatus(AccountStatus),
    CharacterDelete(CharacterDelete),
    UnitDestroy(UnitDestroy),
    DialogOpened(DialogOpened),
    DialogStart(DialogStart),
    DialogEnd(DialogEnd),
    ServerLuaEvent(ServerLuaEvent),
    QuestAbandon(QuestAbandon),
    QuestAccept(QuestAccept),
    QuestState(QuestState),
    QuestComplete(QuestComplete),
    QuestIgnore(QuestIgnore),
    QuestInit(QuestInit),
    QuestMentioned(QuestMentioned),
    QuestObjectiveProgress(QuestObjectiveProgress),
    QuestPeriodicReset(QuestPeriodicReset),
    QuestShareOffer(QuestShareOffer),
    QuestTrack(QuestTrack),
    QuestRetry(QuestRetry),
    EnterWorldHandoff(EnterWorldHandoff),
    Emote(Emote),
    UnitEmote(UnitEmote),
    CostumeForgetUnlockedItem(CostumeForgetUnlockedItem),
    WorldEnvelope(WorldEnvelope),
    FriendshipAddByIdentity(FriendshipAddByIdentity),
    FriendshipAddByName(FriendshipAddByName),
    FriendshipAdded(FriendshipAdded),
    FriendshipInvitesSnapshot(FriendshipInvitesSnapshot),
    FriendshipInviteRemoved(FriendshipInviteRemoved),
    FriendshipInviteRespond(FriendshipInviteRespond),
    FriendshipInvitesMarkSeen(FriendshipInvitesMarkSeen),
    FriendshipSnapshot(FriendshipSnapshot),
    FriendshipRemoveByIdentity(FriendshipRemoveByIdentity),
    FriendshipRemoveByName(FriendshipRemoveByName),
    FriendshipRemoved(FriendshipRemoved),
    FriendshipResult(FriendshipResult),
    FriendshipOnlineStatusUpdate(FriendshipOnlineStatusUpdate),
    FortunesFlipCardRequest(FortunesFlipCardRequest),
    FortunesCardFlipUpdate(FortunesCardFlipUpdate),
    FortunesErrorOrStatus(FortunesErrorOrStatus),
    FortunesSessionAndDrawResult(FortunesSessionAndDrawResult),
    FortunesLootPoolSnapshot(FortunesLootPoolSnapshot),
    FortunesOpenSessionRequest(FortunesOpenSessionRequest),
    FortunesSpendCoinRequest(FortunesSpendCoinRequest),
    RealmRedirect(RealmRedirect),
    InboundWorldEnvelope(InboundWorldEnvelope),
    RealmBroadcast(RealmBroadcast),
    LoginBlob(LoginBlob),
    GroupMemberAdded(GroupMemberAdded),
    GroupSetFlags(GroupSetFlags),
    GroupSetMemberFlags(GroupSetMemberFlags),
    GroupFlagsChanged(GroupFlagsChanged),
    GroupSetInstanceDifficulty(GroupSetInstanceDifficulty),
    GroupInvite(GroupInvite),
    GroupInviteResponse(GroupInviteResponse),
    GroupInviteResult(GroupInviteResult),
    GroupInvited(GroupInvited),
    GroupJoined(GroupJoined),
    GroupKick(GroupKick),
    GroupLeave(GroupLeave),
    GroupLeft(GroupLeft),
    GroupSetLootRules(GroupSetLootRules),
    GroupLootRulesChanged(GroupLootRulesChanged),
    GroupSetTargetMarker(GroupSetTargetMarker),
    GroupMemberFlagsChanged(GroupMemberFlagsChanged),
    GroupActionResult(GroupActionResult),
    GroupPromote(GroupPromote),
    GroupLeaderChanged(GroupLeaderChanged),
    GroupReadyCheckStart(GroupReadyCheckStart),
    GroupReadyCheckStarted(GroupReadyCheckStarted),
    GroupMemberRemoved(GroupMemberRemoved),
    GroupTargetMarkerSet(GroupTargetMarkerSet),
    QuestShareResponse(QuestShareResponse),
    QuestShare(QuestShare),
    QuestShareResult(QuestShareResult),
    GroupMemberStats(GroupMemberStats),
    GroupMemberPlace(GroupMemberPlace),
    GroupMemberPositions(GroupMemberPositions),
    AbilityButton(AbilityButton),
    HousingPlacedResidences(HousingPlacedResidences),
    HousingDecorRecords(HousingDecorRecords),
    HousingResidenceRecords(HousingResidenceRecords),
    HousingPlotRecords(HousingPlotRecords),
    HousingDecorPropTransform(HousingDecorPropTransform),
    DepositDecorItem(DepositDecorItem),
    RequestCommunityRemoveResidence(RequestCommunityRemoveResidence),
    CrateAllDecor(CrateAllDecor),
    HousingUnsent04ED(HousingUnsent04ED),
    DonateDecorToCommunity(DonateDecorToCommunity),
    HousingHarvestItemsSent(HousingHarvestItemsSent),
    HousingNeighborhoodName(HousingNeighborhoodName),
    HousingUnsent0504(HousingUnsent0504),
    HousingNeighborhoodRecords(HousingNeighborhoodRecords),
    HousingNeighborRecords(HousingNeighborRecords),
    HousingPlugCatalog(HousingPlugCatalog),
    ModifyResidenceDecor(ModifyResidenceDecor),
    UpdateHousingDecor(UpdateHousingDecor),
    UpdateInteriorWallpaper(UpdateInteriorWallpaper),
    SetResidenceOptions(SetResidenceOptions),
    UpdateHousingPlug(UpdateHousingPlug),
    InviteHousingNeighbor(InviteHousingNeighbor),
    AnswerNeighborInvite(AnswerNeighborInvite),
    HousingNeighborInvite(HousingNeighborInvite),
    EvictHousingNeighbor(EvictHousingNeighbor),
    HousingNeighborEntry0516(HousingNeighborEntry0516),
    SetNeighborPermission(SetNeighborPermission),
    HousingNeighborUpdate(HousingNeighborUpdate),
    HousingPlotDecorCrated(HousingPlotDecorCrated),
    HousingUnsent0522(HousingUnsent0522),
    HousingUnsent0523(HousingUnsent0523),
    RequestPlugCatalog(RequestPlugCatalog),
    HousingCommunitySearchRecords(HousingCommunitySearchRecords),
    HousingResidenceSearchRecords(HousingResidenceSearchRecords),
    RenameResidence(RenameResidence),
    RequestHousingPlacedResidences(RequestHousingPlacedResidences),
    RequestCommunityPlacement(RequestCommunityPlacement),
    RequestRandomCommunityList(RequestRandomCommunityList),
    RequestRandomResidenceList(RequestRandomResidenceList),
    RequestReturnHome(RequestReturnHome),
    HousingUnnamed052F(HousingUnnamed052F),
    VisitHousingResidence(VisitHousingResidence),
    HousingResidencePrivilege(HousingResidencePrivilege),
    HousingResult(HousingResult),
    SetCommunityPrivacy(SetCommunityPrivacy),
    BindHousingDecorUnit(BindHousingDecorUnit),
    HousingPlotPresentationUpdate(HousingPlotPresentationUpdate),
    SetResidenceEditMode(SetResidenceEditMode),
    InspectUnitRequest(InspectUnitRequest),
    InspectUnitResponse(InspectUnitResponse),
    ItemFlags(ItemFlags),
    ItemSwap(ItemSwap),
    ItemMove(ItemMove),
    ItemOperationError(ItemOperationError),
    ItemInstanceData(ItemInstanceData),
    ItemMultipliers(ItemMultipliers),
    ItemSlotValues(ItemSlotValues),
    InputKeySetRequest(InputKeySetRequest),
    LeavePendingRemovalInstance(LeavePendingRemovalInstance),
    SessionAuth(SessionAuth),
    LoginFlag(LoginFlag),
    LoginRequest(LoginRequest),
    LeaveWorld(LeaveWorld),
    CharacterInfoRequest(CharacterInfoRequest),
    CharacterNameReply(CharacterNameReply),
    CharacterInfoReply(CharacterInfoReply),
    MailActionResult(MailActionResult),
    MailList(MailList),
    MailRemoved(MailRemoved),
    MailAttachmentTaken(MailAttachmentTaken),
    MatchingRoleCheckResponse(MatchingRoleCheckResponse),
    LeaveAllQueues(LeaveAllQueues),
    LeaveQueue(LeaveQueue),
    LeaveQueueAsGroup(LeaveQueueAsGroup),
    MatchReadyCancel(MatchReadyCancel),
    MatchFinished(MatchFinished),
    MatchEntered(MatchEntered),
    MatchExited(MatchExited),
    MatchReadyInProgress(MatchReadyInProgress),
    MatchJoined(MatchJoined),
    MatchReadyResponse(MatchReadyResponse),
    MatchReady(MatchReady),
    PendingMemberUpdate(PendingMemberUpdate),
    LookForMatchReplacements(LookForMatchReplacements),
    LeaveGame(LeaveGame),
    MatchLeft(MatchLeft),
    QueueJoined(QueueJoined),
    QueueResult(QueueResult),
    QueueState(QueueState),
    QueueForMatch(QueueForMatch),
    RoleCheckStarted(RoleCheckStarted),
    MatchLookingForReplacements(MatchLookingForReplacements),
    QueuePartyForMatch(QueuePartyForMatch),
    QueueRandomMatch(QueueRandomMatch),
    QueueRandomPartyMatch(QueueRandomPartyMatch),
    StopLookingForMatchReplacements(StopLookingForMatchReplacements),
    MatchStoppedLookingForReplacements(MatchStoppedLookingForReplacements),
    TransferIntoMatch(TransferIntoMatch),
    MovementControlMode(MovementControlMode),
    ControlAck(ControlAck),
    SetControlledUnit(SetControlledUnit),
    ClientUnitCommands(ClientUnitCommands),
    UnitCommands(UnitCommands),
    ControlRevoked(ControlRevoked),
    ZoneChanged(ZoneChanged),
    ClientOptionValue(ClientOptionValue),
    LoginFailure(LoginFailure),
    DisabledGameplaySystems(DisabledGameplaySystems),
    PrerequisiteFailure(PrerequisiteFailure),
    ExperimentationOpen(ExperimentationOpen),
    ScanBotState(ScanBotState),
    ExperimentationSolved(ExperimentationSolved),
    SettlerBuildResult(SettlerBuildResult),
    SettlerDepotOpen(SettlerDepotOpen),
    SettlerHubStatus(SettlerHubStatus),
    SettlerHubReward(SettlerHubReward),
    SettlerBuildTier(SettlerBuildTier),
    SettlerGroupStatus(SettlerGroupStatus),
    SettlerImprovementUsed(SettlerImprovementUsed),
    SettlerInfrastructureComplete(SettlerInfrastructureComplete),
    SettlerInfrastructureUpdate(SettlerInfrastructureUpdate),
    SettlerInfrastructureStarted(SettlerInfrastructureStarted),
    SoldierBuildOpen(SoldierBuildOpen),
    SoldierOrdersText(SoldierOrdersText),
    SoldierHoldoutUnitAdd(SoldierHoldoutUnitAdd),
    SoldierHoldoutNextWave(SoldierHoldoutNextWave),
    SoldierHoldoutUnitRemove(SoldierHoldoutUnitRemove),
    SoldierHoldoutStatus(SoldierHoldoutStatus),
    SoldierHoldoutEnd(SoldierHoldoutEnd),
    SoldierBuildRequest(SoldierBuildRequest),
    SoldierWhackAMoleBurrows(SoldierWhackAMoleBurrows),
    SoldierHoldoutDeath(SoldierHoldoutDeath),
    SoldierBuildCredits(SoldierBuildCredits),
    SoldierTowerBuilt(SoldierTowerBuilt),
    CancelPendingWorldRemoval0687(CancelPendingWorldRemoval0687),
    CancelPendingWorldRemoval0688(CancelPendingWorldRemoval0688),
    PendingWorldRemovalWarning(PendingWorldRemovalWarning),
    ActionBarUnitPetCommand(ActionBarUnitPetCommand),
    ScanBotName(ScanBotName),
    PetFlairUnlocked(PetFlairUnlocked),
    PetSetStance(PetSetStance),
    PetStanceChanged(PetStanceChanged),
    PlayedTimeRequest(PlayedTimeRequest),
    PlayedTimeResponse(PlayedTimeResponse),
    PathChangeRequest(PathChangeRequest),
    PathChangeResult(PathChangeResult),
    PathRefresh(PathRefresh),
    PathEpisodeSnapshot(PathEpisodeSnapshot),
    ScavengerClueUnitRemove(ScavengerClueUnitRemove),
    ScavengerClueRemove(ScavengerClueRemove),
    ScavengerClueLocation(ScavengerClueLocation),
    ScavengerClueUnits(ScavengerClueUnits),
    PathMissionsUnlocked(PathMissionsUnlocked),
    PathMissionUpdate(PathMissionUpdate),
    PathInitialization(PathInitialization),
    PathUnlockRequest(PathUnlockRequest),
    PathUnlockResult(PathUnlockResult),
    PathSetCurrentEpisode(PathSetCurrentEpisode),
    PTRCharacterCopy(PTRCharacterCopy),
    PTRCharacterCopyQueued(PTRCharacterCopyQueued),
    PublicEventCastVote(PublicEventCastVote),
    PublicEventVoteStart(PublicEventVoteStart),
    PublicEventVoteEnd(PublicEventVoteEnd),
    PublicEventVoteSync(PublicEventVoteSync),
    PublicEventVoteTallied(PublicEventVoteTallied),
    QueueFinished(QueueFinished),
    QueueStatus(QueueStatus),
    RandomRollRequest(RandomRollRequest),
    RandomRollResult(RandomRollResult),
    CinematicCameraVectorReport(CinematicCameraVectorReport),
    CinematicCameraSplineReport(CinematicCameraSplineReport),
    CinematicCameraUnitReport(CinematicCameraUnitReport),
    CinematicState(CinematicState),
    CinematicWhiteOutFinished(CinematicWhiteOutFinished),
    LocalizedFloater(LocalizedFloater),
    CommunicatorText(CommunicatorText),
    UnitSay(UnitSay),
    UnitDialogBlocked(UnitDialogBlocked),
    CommunicatorMessage(CommunicatorMessage),
    StoryPanelById(StoryPanelById),
    StoryPanelText(StoryPanelText),
    UnitYell(UnitYell),
    RealmList(RealmList),
    RealmTransferResult(RealmTransferResult),
    PetDespawned(PetDespawned),
    CharacterRename(CharacterRename),
    SetCharacterTitle(SetCharacterTitle),
    ClaimDailyLoginRewards(ClaimDailyLoginRewards),
    OpenFortunesWorldNotify(OpenFortunesWorldNotify),
    ClaimPremiumLockboxKey(ClaimPremiumLockboxKey),
    RealmJoinRedirect(RealmJoinRedirect),
    RealmListRefreshRequest(RealmListRefreshRequest),
    ResetInstancesSlashRequest(ResetInstancesSlashRequest),
    RewardTrackEntryUpdate(RewardTrackEntryUpdate),
    ClaimRewardTrackPoint(ClaimRewardTrackPoint),
    ChooseActiveRewardTrack(ChooseActiveRewardTrack),
    RewardTracksSnapshot(RewardTracksSnapshot),
    RewardTrackProgressUpdate(RewardTrackProgressUpdate),
    CharacterSelect(CharacterSelect),
    SelectRealm(SelectRealm),
    CharacterListRequest(CharacterListRequest),
    SetInteraction(SetInteraction),
    PetSetFlairInSlot(PetSetFlairInSlot),
    LootList(LootList),
    SpellGo(SpellGo),
    SpellEffectRemoved(SpellEffectRemoved),
    SpellReflectedDamage(SpellReflectedDamage),
    PlayerEffectRemoved(PlayerEffectRemoved),
    SpellEffectDamageList(SpellEffectDamageList),
    SpellFinishWithReason(SpellFinishWithReason),
    SpellFailed(SpellFailed),
    SpellTargetResults(SpellTargetResults),
    SpellCastResult(SpellCastResult),
    SpellStartOwn(SpellStartOwn),
    SpellFinish(SpellFinish),
    SpellStart(SpellStart),
    CancelCast(CancelCast),
    CancelBuff(CancelBuff),
    SpellCooldown(SpellCooldown),
    SpellCooldownsCleared(SpellCooldownsCleared),
    SpellTargetDurationReset(SpellTargetDurationReset),
    SpellTargetStacks(SpellTargetStacks),
    SpellTargetsRemoved(SpellTargetsRemoved),
    SpellEffectDuration(SpellEffectDuration),
    SpellTargetStackRemoved(SpellTargetStackRemoved),
    SpellThresholdClear(SpellThresholdClear),
    SpellThresholdCancel(SpellThresholdCancel),
    SpellThresholdStart(SpellThresholdStart),
    SpellThresholdUpdate(SpellThresholdUpdate),
    SpellTargetAdded(SpellTargetAdded),
    SpellTargetEffectsExpired(SpellTargetEffectsExpired),
    StorefrontGiftOffer(StorefrontGiftOffer),
    StorefrontPurchaseOffer(StorefrontPurchaseOffer),
    StorefrontCatalogRequest(StorefrontCatalogRequest),
    StorefrontHistoryRequest(StorefrontHistoryRequest),
    ReportBug(ReportBug),
    SupportStuck(SupportStuck),
    TakeAccountItem(TakeAccountItem),
    TaxiLanding(TaxiLanding),
    ServerTimeOfDay(ServerTimeOfDay),
    CraftingAdditive(CraftingAdditive),
    ProfessionModifiers(ProfessionModifiers),
    CraftingAbandon(CraftingAbandon),
    TradeskillPickTalent(TradeskillPickTalent),
    CraftingCompleteCircuit(CraftingCompleteCircuit),
    CraftingComplete(CraftingComplete),
    CraftingCraftItemCatalyst(CraftingCraftItemCatalyst),
    CraftingCraftItem(CraftingCraftItem),
    CraftingFinish(CraftingFinish),
    CraftingCurrentCraft(CraftingCurrentCraft),
    ProfessionsLoad(ProfessionsLoad),
    TradeskillLearn(TradeskillLearn),
    TradeskillResetTalents(TradeskillResetTalents),
    RuneSlotAdd(RuneSlotAdd),
    RuneSlotClear(RuneSlotClear),
    RuneInstall(RuneInstall),
    RuneSlotReroll(RuneSlotReroll),
    TradeskillSigilResult(TradeskillSigilResult),
    SchematicRemoveLearned(SchematicRemoveLearned),
    SchematicAddLearned(SchematicAddLearned),
    ProfessionUpdate(ProfessionUpdate),
    TradeskillRelearnCooldown(TradeskillRelearnCooldown),
    RealmTransferDestinations(RealmTransferDestinations),
    VehiclePassengerAdded(VehiclePassengerAdded),
    PlayUnitVoiceSound(PlayUnitVoiceSound),
    UnitAware(UnitAware),
    UnitCCStateSet(UnitCCStateSet),
    UnitCCStateRemove(UnitCCStateRemove),
    UnitDisplayFlags(UnitDisplayFlags),
    UnitDeathState(UnitDeathState),
    DuelAccepted(DuelAccepted),
    DuelFinished(DuelFinished),
    DuelBegin(DuelBegin),
    DuelRequest(DuelRequest),
    UnitEvaded(UnitEvaded),
    UnitCombatState(UnitCombatState),
    UnitMountLink(UnitMountLink),
    LootOwnerCleared(LootOwnerCleared),
    LootRollChoiceNotice(LootRollChoiceNotice),
    LootRollResult(LootRollResult),
    UnitDestroyedByEvent(UnitDestroyedByEvent),
    LootItemNotice(LootItemNotice),
    UnitScanCreatureInfo(UnitScanCreatureInfo),
    UnitScanState(UnitScanState),
    UnitScanSpecimenSurvey(UnitScanSpecimenSurvey),
    UnitScanFieldStudy(UnitScanFieldStudy),
    UnitSettlerImprovementInfo(UnitSettlerImprovementInfo),
    SettlerHubValues(SettlerHubValues),
    UnitPath(UnitPath),
    VehiclePassengerRemoved(VehiclePassengerRemoved),
    UnitIndexedValue(UnitIndexedValue),
    UnitStealth(UnitStealth),
    UnitUnaware(UnitUnaware),
    UnitModelUpdate(UnitModelUpdate),
    UnitTargetThreat(UnitTargetThreat),
    TargetThreatList(TargetThreatList),
    UnitThreatEntry(UnitThreatEntry),
    VendorItems(VendorItems),
    CostumeUnlockItemFromInventory(CostumeUnlockItemFromInventory),
    AbilityCharges(AbilityCharges),
    PlayerCounterUpdate(PlayerCounterUpdate),
    RewardProperties(RewardProperties),
    PlayerHealth(PlayerHealth),
    UnitItemVisuals(UnitItemVisuals),
    UnitAffiliationUpdate(UnitAffiliationUpdate),
    UnitStatFloat(UnitStatFloat),
    UnitHealth(UnitHealth),
    UnitStatInteger(UnitStatInteger),
    UnitProperties(UnitProperties),
    UnitPostureStateUpdate(UnitPostureStateUpdate),
    UnitStatMax(UnitStatMax),
    ItemUseRequest(ItemUseRequest),
    AccountCurrencyList(AccountCurrencyList),
    AccountCurrencyUpdate(AccountCurrencyUpdate),
    AccountItemList(AccountItemList),
    DailyLoginRewardState(DailyLoginRewardState),
    AccountOperationResults(AccountOperationResults),
    AccountEntitlementUpdate(AccountEntitlementUpdate),
    AccountItemAdd(AccountItemAdd),
    AccountPendingItemAdd(AccountPendingItemAdd),
    AccountPendingItemsClear(AccountPendingItemsClear),
    AccountPendingItemsList(AccountPendingItemsList),
    AccountItemRemove(AccountItemRemove),
    AccountPendingItemGroupRemove(AccountPendingItemGroupRemove),
    AccountTier(AccountTier),
    StoreCatalogReady(StoreCatalogReady),
    StoreCatalogHeader(StoreCatalogHeader),
    StoreCatalogUpdated(StoreCatalogUpdated),
    StoreCatalogOffers(StoreCatalogOffers),
    StorePurchaseOfferResult(StorePurchaseOfferResult),
    StoreGiftOfferResult(StoreGiftOfferResult),
    StorePurchaseHistory(StorePurchaseHistory),
    MovementSendIntervalUpdate(MovementSendIntervalUpdate),
    CancelCommodityOrder(CancelCommodityOrder),
    CancelItemAuction(CancelItemAuction),
    ChallengeSharedPrompt(ChallengeSharedPrompt),
    ChallengeShareTimedOut(ChallengeShareTimedOut),
    LootMasterAssign(LootMasterAssign),
    ItemCharges(ItemCharges),
    HideInstanceGameModeDialog(HideInstanceGameModeDialog),
    ElderPointsLimitReached(ElderPointsLimitReached),
    CountdownTimer(CountdownTimer),
    GalacticArchiveReset(GalacticArchiveReset),
    GalacticArchiveUnlockRequest(GalacticArchiveUnlockRequest),
    GalacticArchiveArticleUpdate(GalacticArchiveArticleUpdate),
    GalacticArchiveSetViewed(GalacticArchiveSetViewed),
    ShowGuildHolomark(ShowGuildHolomark),
    SetPlayerPreferenceOption(SetPlayerPreferenceOption),
    QuestObjectiveLocationUpdate(QuestObjectiveLocationUpdate),
    PublicEventLiveStatsUpdate(PublicEventLiveStatsUpdate),
    PublicEventLocationUpdate(PublicEventLocationUpdate),
    PublicEventObjectiveSecondaryUpdate(PublicEventObjectiveSecondaryUpdate),
    PublicEventObjectiveRegionUpdate(PublicEventObjectiveRegionUpdate),
    PublicEventTeamChange(PublicEventTeamChange),
    PveRatingUpdate(PveRatingUpdate),
    PvpFlagCooldownClear(PvpFlagCooldownClear),
    PvpFlagCooldownSet(PvpFlagCooldownSet),
    PvpRatingSnapshot(PvpRatingSnapshot),
    RapidTransportRequest(RapidTransportRequest),
    CommitCharacterCustomization(CommitCharacterCustomization),
    RepairItemCompleted(RepairItemCompleted),
    ResetSingleInstance(ResetSingleInstance),
    ShowInstanceRestrictedDialog(ShowInstanceRestrictedDialog),
    SetClassInnateAbilityIndex(SetClassInnateAbilityIndex),
    PlayerPhaseMasks(PlayerPhaseMasks),
    QuestWorldStateUpdate(QuestWorldStateUpdate),
    TogglePvpFlags(TogglePvpFlags),
    PlayAlertSound(PlayAlertSound),
    ActivateToggledSpell(ActivateToggledSpell),
    Sprint(Sprint),
    UnitTaggedByMe(UnitTaggedByMe),
    ElderPointsGained(ElderPointsGained),
    VanityPetUnlocked(VanityPetUnlocked),
    PlayerPrimeLevels(PlayerPrimeLevels),
    ChatChannelJoinRequest(ChatChannelJoinRequest),
    ChatChannelKick(ChatChannelKick),
    ChatChannelLeave(ChatChannelLeave),
    ChatChannelSetModerator(ChatChannelSetModerator),
    ChatChannelSetMute(ChatChannelSetMute),
    ChatChannelPassOwner(ChatChannelPassOwner),
    ChatChannelSetPassword(ChatChannelSetPassword),
    ChatChannelRequestMembers(ChatChannelRequestMembers),
    PetFlairCleared(PetFlairCleared),
    ClientEventTelemetry(ClientEventTelemetry),
    ClientDiagnosticReport(ClientDiagnosticReport),
    ClientRenderProfilerStats(ClientRenderProfilerStats),
    NetworkBandwidthStats(NetworkBandwidthStats),
    ClientFramePerformanceStats(ClientFramePerformanceStats),
    SetClientOptionFlags(SetClientOptionFlags),
    SetCombatLogDisableFlags(SetCombatLogDisableFlags),
    CommodityOrderFilledPartial(CommodityOrderFilledPartial),
    CommodityOrderRemoved(CommodityOrderRemoved),
    CommodityInfoResults(CommodityInfoResults),
    CommunityRenameResult(CommunityRenameResult),
    ContractGoodQualityChanged(ContractGoodQualityChanged),
    CostumeItemUnlockBatchResult(CostumeItemUnlockBatchResult),
    UnitVisualEffects(UnitVisualEffects),
    UnitVisualEffect(UnitVisualEffect),
    UnitVisualGroup(UnitVisualGroup),
    CancelCREDDOrder(CancelCREDDOrder),
    RequestCREDDExchangeInfo(RequestCREDDExchangeInfo),
    CustomerSurveyRequest(CustomerSurveyRequest),
    CustomerSurveySendResult(CustomerSurveySendResult),
    FriendshipAccountAddByEmail(FriendshipAccountAddByEmail),
    FriendshipAccountAddByUpgrade(FriendshipAccountAddByUpgrade),
    FriendshipAccountCharacterOnlineUpdate(FriendshipAccountCharacterOnlineUpdate),
    FriendshipAccountCharacterOffline(FriendshipAccountCharacterOffline),
    FriendshipSetPublicDisplayName(FriendshipSetPublicDisplayName),
    FriendshipAccountDisplayNameUpdate(FriendshipAccountDisplayNameUpdate),
    FriendshipAccountSetPrivateData(FriendshipAccountSetPrivateData),
    FriendshipSetIgnoreStrangerInvites(FriendshipSetIgnoreStrangerInvites),
    FriendshipAccountInvitesSnapshot(FriendshipAccountInvitesSnapshot),
    FriendshipAccountInviteRemoved(FriendshipAccountInviteRemoved),
    FriendshipAccountInviteRespond(FriendshipAccountInviteRespond),
    FriendshipAccountInviteMarkSeen(FriendshipAccountInviteMarkSeen),
    FriendshipAccountFriendsSnapshot(FriendshipAccountFriendsSnapshot),
    FriendshipAccountLocationUpdate(FriendshipAccountLocationUpdate),
    FriendshipAccountPersonalFlagsUpdate(FriendshipAccountPersonalFlagsUpdate),
    FriendshipAccountPersonalStatusSnapshot(FriendshipAccountPersonalStatusSnapshot),
    FriendshipSetAccountPresenceState(FriendshipSetAccountPresenceState),
    FriendshipAccountPresenceUpdate(FriendshipAccountPresenceUpdate),
    FriendshipSetPublicNote(FriendshipSetPublicNote),
    FriendshipAccountPublicNoteUpdate(FriendshipAccountPublicNoteUpdate),
    FriendshipAccountPrivateNoteUpdate(FriendshipAccountPrivateNoteUpdate),
    FriendshipAccountRemove(FriendshipAccountRemove),
    FriendshipAccountRemoved(FriendshipAccountRemoved),
    FriendshipAccountLastOnlineUpdate(FriendshipAccountLastOnlineUpdate),
    FriendshipAccountCharacterLevelUpdate(FriendshipAccountCharacterLevelUpdate),
    FriendshipSetAutoResponseMessages(FriendshipSetAutoResponseMessages),
    FriendshipGetLocationsRequest(FriendshipGetLocationsRequest),
    FriendshipLocationsResponse(FriendshipLocationsResponse),
    FriendshipCharacterLevelUpdate(FriendshipCharacterLevelUpdate),
    FriendshipSetNoteByIdentity(FriendshipSetNoteByIdentity),
    FriendshipSetNoteByName(FriendshipSetNoteByName),
    FriendshipNoteUpdated(FriendshipNoteUpdated),
    FriendshipTypeUpdated(FriendshipTypeUpdated),
    ServerConsoleCommand(ServerConsoleCommand),
    RequestCommodityInfo(RequestCommodityInfo),
    RequestCREDDHistory(RequestCREDDHistory),
    RequestOwnedCommodityOrders(RequestOwnedCommodityOrders),
    RequestOwnedItemAuctions(RequestOwnedItemAuctions),
    GiftPendingItemGroupToAccount(GiftPendingItemGroupToAccount),
    GiftPendingItemGroupToCharacter(GiftPendingItemGroupToCharacter),
    ConfirmPartialUnlockRequest(ConfirmPartialUnlockRequest),
    GroupGotoInstance(GroupGotoInstance),
    GroupInstanceDifficultyChanged(GroupInstanceDifficultyChanged),
    GroupJoinRequest(GroupJoinRequest),
    GroupJoinRequested(GroupJoinRequested),
    GroupLeaderPhaseChanged(GroupLeaderPhaseChanged),
    GroupMemberMatchPenalties(GroupMemberMatchPenalties),
    GroupMentorAreaDialogClosed(GroupMentorAreaDialogClosed),
    GroupCancelMentoring(GroupCancelMentoring),
    GroupAcceptMentoring(GroupAcceptMentoring),
    GroupReferral(GroupReferral),
    GroupRequestResponse(GroupRequestResponse),
    GroupRequestResult(GroupRequestResult),
    GroupSetMemberOrder(GroupSetMemberOrder),
    GroupMaxSizeChanged(GroupMaxSizeChanged),
    GroupSwapMemberOrder(GroupSwapMemberOrder),
    GroupMemberPrimeLevels(GroupMemberPrimeLevels),
    GuildBankItemAdded(GuildBankItemAdded),
    GuildBankItemRemoved(GuildBankItemRemoved),
    GuildBankMoveItem(GuildBankMoveItem),
    GuildBankTransferItem(GuildBankTransferItem),
    GuildBankItemStackUpdate(GuildBankItemStackUpdate),
    GuildBankOpenTab(GuildBankOpenTab),
    GuildBankTabCountUpdate(GuildBankTabCountUpdate),
    GuildBankTabNamesUpdate(GuildBankTabNamesUpdate),
    GuildBankTabSnapshot(GuildBankTabSnapshot),
    GuildClassificationUpdate(GuildClassificationUpdate),
    GuildCreate(GuildCreate),
    GuildEventLogAdded(GuildEventLogAdded),
    GuildEventLogList(GuildEventLogList),
    GuildEventLogRemoved(GuildEventLogRemoved),
    GuildFlagsUpdate(GuildFlagsUpdate),
    GuildCurrencyAndInfluenceUpdate(GuildCurrencyAndInfluenceUpdate),
    GuildInfoMessageUpdate(GuildInfoMessageUpdate),
    GuildInviteRespond(GuildInviteRespond),
    GuildInviteNotify(GuildInviteNotify),
    GuildJoined(GuildJoined),
    GuildLeft(GuildLeft),
    GuildSnapshot(GuildSnapshot),
    GuildRecruitmentAvailabilityUpdate(GuildRecruitmentAvailabilityUpdate),
    GuildRosterBatch(GuildRosterBatch),
    GuildBankWithdrawUpdate(GuildBankWithdrawUpdate),
    GuildMemberRemoved(GuildMemberRemoved),
    GuildMemberUpdated(GuildMemberUpdated),
    GuildMessageOfTheDayUpdate(GuildMessageOfTheDayUpdate),
    GuildModifyStandard(GuildModifyStandard),
    GuildBankTransferMoney(GuildBankTransferMoney),
    GuildNameplateChange(GuildNameplateChange),
    UnitGuildNameplateChanged(UnitGuildNameplateChanged),
    GuildRenamed(GuildRenamed),
    GuildOperation(GuildOperation),
    GuildActivatePerk(GuildActivatePerk),
    GuildRenameBankTab(GuildRenameBankTab),
    GuildPerkActivated(GuildPerkActivated),
    GuildPerkDeactivated(GuildPerkDeactivated),
    GuildPerkUnlocked(GuildPerkUnlocked),
    GuildPvpStatsUpdate(GuildPvpStatsUpdate),
    GuildQueueStateChanged(GuildQueueStateChanged),
    GuildRanksUpdate(GuildRanksUpdate),
    GuildResult(GuildResult),
    GuildBankResult(GuildBankResult),
    GuildSetStandard(GuildSetStandard),
    GuildStandardChanged(GuildStandardChanged),
    UnitGuildMembershipsUpdate(UnitGuildMembershipsUpdate),
    ICCommJoinChannelRequest(ICCommJoinChannelRequest),
    ICCommJoinResult(ICCommJoinResult),
    ICCommChannelJoined(ICCommChannelJoined),
    ICCommLeaveChannel(ICCommLeaveChannel),
    ICCommChannelLeft(ICCommChannelLeft),
    ICCommSendMessage(ICCommSendMessage),
    ICCommSendMessageResult(ICCommSendMessageResult),
    ICCommThrottledNotify(ICCommThrottledNotify),
    ICCommChannelMessage(ICCommChannelMessage),
    InstanceSetBusy(InstanceSetBusy),
    PlaceItemAuctionBid(PlaceItemAuctionBid),
    ItemAuctionBidPosted(ItemAuctionBidPosted),
    ItemAuctionBidResult(ItemAuctionBidResult),
    ItemAuctionExpired(ItemAuctionExpired),
    ItemAuctionOutbid(ItemAuctionOutbid),
    ItemAuctionSearchResults(ItemAuctionSearchResults),
    ItemAuctionWon(ItemAuctionWon),
    ItemAuctionCancelResult(ItemAuctionCancelResult),
    MailItemDeprecationAlert(MailItemDeprecationAlert),
    KeyBindingSetData(KeyBindingSetData),
    SetCurrentInputKeySet(SetCurrentInputKeySet),
    PveLeaderboardData(PveLeaderboardData),
    PvpLeaderboardData(PvpLeaderboardData),
    EldanForgeRequest(EldanForgeRequest),
    MatchingRatedPvpState(MatchingRatedPvpState),
    MatchingEligibilityUpdate(MatchingEligibilityUpdate),
    MatchVoteKickInitiate(MatchVoteKickInitiate),
    MatchVoteSurrenderInitiate(MatchVoteSurrenderInitiate),
    MatchingPenaltyUpdate(MatchingPenaltyUpdate),
    PvpDeathmatchPoolUpdate(PvpDeathmatchPoolUpdate),
    MatchingPvpInactivityAlert(MatchingPvpInactivityAlert),
    PvpKillNotification(PvpKillNotification),
    PvpMatchStateInit(PvpMatchStateInit),
    PvpMatchFinished(PvpMatchFinished),
    PvpMatchStateUpdate(PvpMatchStateUpdate),
    PvpRatingUpdate(PvpRatingUpdate),
    PvpMatchTeamInfo(PvpMatchTeamInfo),
    MatchRoleCheckMemberNotice(MatchRoleCheckMemberNotice),
    MatchQueueDebugDump(MatchQueueDebugDump),
    MatchVoteKickCanceled(MatchVoteKickCanceled),
    MatchVoteKickFailed(MatchVoteKickFailed),
    MatchVoteKickBegin(MatchVoteKickBegin),
    MatchVoteKickResult(MatchVoteKickResult),
    MatchCastVoteKick(MatchCastVoteKick),
    MatchVoteKickSucceeded(MatchVoteKickSucceeded),
    MatchVoteSurrenderEnd(MatchVoteSurrenderEnd),
    MatchVoteSurrenderBegin(MatchVoteSurrenderBegin),
    MatchVoteSurrenderResult(MatchVoteSurrenderResult),
    MatchCastVoteSurrender(MatchCastVoteSurrender),
    MatchingAverageWaitTimeUpdate(MatchingAverageWaitTimeUpdate),
    OwnedCommodityOrders(OwnedCommodityOrders),
    OwnedItemAuctions(OwnedItemAuctions),
    PetCustomizationFailed(PetCustomizationFailed),
    ReportPlayerSpamOrAbuse(ReportPlayerSpamOrAbuse),
    SubmitSupportTicket(SubmitSupportTicket),
    PostCommodityOrder(PostCommodityOrder),
    PostCommodityOrderResult(PostCommodityOrderResult),
    PostItemAuction(PostItemAuction),
    PostItemAuctionResult(PostItemAuctionResult),
    PrimalMatrixStateUpdate(PrimalMatrixStateUpdate),
    InitiatePTRCharacterCopyInWorld(InitiatePTRCharacterCopyInWorld),
    PublicEventBombDropped(PublicEventBombDropped),
    PublicEventBombStatus(PublicEventBombStatus),
    PublicEventObjectiveStartNotify(PublicEventObjectiveStartNotify),
    PublicEventRequestScoreboard(PublicEventRequestScoreboard),
    ActivePublicEventState(ActivePublicEventState),
    RaidInfoRequest(RaidInfoRequest),
    RaidInfoResponse(RaidInfoResponse),
    GenericMapNodeState(GenericMapNodeState),
    GenericMapNodeSelect(GenericMapNodeSelect),
    GenericMapShow(GenericMapShow),
    StoryPanelDialogHide(StoryPanelDialogHide),
    RealmFirstAchievementAnnounce(RealmFirstAchievementAnnounce),
    RealmMessages(RealmMessages),
    RedeemCREDD(RedeemCREDD),
    VisualEffectsEnd(VisualEffectsEnd),
    VisualEffectEnd(VisualEffectEnd),
    UnitVisualEffectsEnd(UnitVisualEffectsEnd),
    RenameCommunity(RenameCommunity),
    PvpLeaderboardRequest(PvpLeaderboardRequest),
    PveLeaderboardRequest(PveLeaderboardRequest),
    PlayerLevelUpBroadcastRequest(PlayerLevelUpBroadcastRequest),
    ReturnPendingGift(ReturnPendingGift),
    RewardRotationGrantRemove(RewardRotationGrantRemove),
    RewardRotationGrantsSnapshot(RewardRotationGrantsSnapshot),
    RewardRotationGrantUpdate(RewardRotationGrantUpdate),
    RewardRotationsUpdate(RewardRotationsUpdate),
    RewardRotationGrantAdd(RewardRotationGrantAdd),
    RequestRewardRotationUpdate(RequestRewardRotationUpdate),
    RequestItemAuctions(RequestItemAuctions),
    DestinationArrowUpdate(DestinationArrowUpdate),
    SpellInteractionResult(SpellInteractionResult),
    SplineCreate(SplineCreate),
    SplineCloneOffset(SplineCloneOffset),
    SplineDestroy(SplineDestroy),
    SplineKeepAliveQuery(SplineKeepAliveQuery),
    SteamAuthSessionTicket(SteamAuthSessionTicket),
    StorefrontCompleteOrderVirtualCurrencyPackage(StorefrontCompleteOrderVirtualCurrencyPackage),
    StorefrontPurchaseVirtualCurrencyPackage(StorefrontPurchaseVirtualCurrencyPackage),
    SummonVanityPet(SummonVanityPet),
    SubmitSuggestion(SubmitSuggestion),
    WorldSessionResetTrigger(WorldSessionResetTrigger),
    MapTrackedUnitDisable(MapTrackedUnitDisable),
    MapTrackedUnitUpdate(MapTrackedUnitUpdate),
    UnitTetherAnchor(UnitTetherAnchor),
    PlayerModifierRemove(PlayerModifierRemove),
    UnitMiniMapMarkerChanged(UnitMiniMapMarkerChanged),
    LootItemLootable(LootItemLootable),
    UnitVisibility(UnitVisibility),
    PublicEventUnitSnapshot(PublicEventUnitSnapshot),
    PublicEventUnitDelta(PublicEventUnitDelta),
    UnitPvpFlagsUpdate(UnitPvpFlagsUpdate),
    UnitLinkTargetUpdate(UnitLinkTargetUpdate),
    PlayerModifierSet(PlayerModifierSet),
    CharacterEntitlementUpdate(CharacterEntitlementUpdate),
    UnitExperienceGainList(UnitExperienceGainList),
    UnitIdListUpdate(UnitIdListUpdate),
    UnitGroupChanged(UnitGroupChanged),
    UnitAuxiliaryValueUpdate(UnitAuxiliaryValueUpdate),
    UnitTaggerUpdate(UnitTaggerUpdate),
    UnitHealthCeiling(UnitHealthCeiling),
    UnitHealthFloor(UnitHealthFloor),
    SpellCastWithServiceToken(SpellCastWithServiceToken),
    WarPartyBossTokensUpdate(WarPartyBossTokensUpdate),
    WarPartyMatchResults(WarPartyMatchResults),
    WarPartyListBossTokensRequest(WarPartyListBossTokensRequest),
    WarplotBattleStateUpdate(WarplotBattleStateUpdate),
    WhoRequest(WhoRequest),
    WhoResponse(WhoResponse),
    ZoneMapUpdateHexGroup(ZoneMapUpdateHexGroup),
    AccountEntitlements(AccountEntitlements),
    AccountItemCooldowns(AccountItemCooldowns),
    AccountWeeklyOmnibits(AccountWeeklyOmnibits),
    AccountPrivilegeRestrictionUpdate(AccountPrivilegeRestrictionUpdate),
    AccountSupportTicketResult(AccountSupportTicketResult),
    AccountItemCooldownUpdate(AccountItemCooldownUpdate),
    AccountPendingItemRemove(AccountPendingItemRemove),
    AccountWalletUpdate(AccountWalletUpdate),
    CharacterGenericUnlockList(CharacterGenericUnlockList),
    CharacterGenericUnlockAdded(CharacterGenericUnlockAdded),
    AccountGenericUnlockAdded(AccountGenericUnlockAdded),
    AccountGenericUnlockSnapshot(AccountGenericUnlockSnapshot),
    GenericUnlockResult(GenericUnlockResult),
    StoreError(StoreError),
    StoreCompleteOrderVirtualCurrencyPackageResult(StoreCompleteOrderVirtualCurrencyPackageResult),
    StorePurchaseVirtualCurrencyPackageResult(StorePurchaseVirtualCurrencyPackageResult),
}

impl AnyMessage {
    /// Decode `payload` as the message `opcode` names; only pad bits may follow it.
    pub fn decode(opcode: u16, payload: &[u8]) -> Result<Self, DecodeError> {
        let mut r = BitReader::new(payload);
        let m = match opcode {
            Ping::OPCODE => Self::Ping(Ping::decode(&mut r)?),
            Pong::OPCODE => Self::Pong(Pong::decode(&mut r)?),
            NoOp::OPCODE => Self::NoOp(NoOp::decode(&mut r)?),
            ServerHello::OPCODE => Self::ServerHello(ServerHello::decode(&mut r)?),
            MaxCharacterLevelAchieved::OPCODE => Self::MaxCharacterLevelAchieved(MaxCharacterLevelAchieved::decode(&mut r)?),
            WorldEntered::OPCODE => Self::WorldEntered(WorldEntered::decode(&mut r)?),
            PetSpawned::OPCODE => Self::PetSpawned(PetSpawned::decode(&mut r)?),
            ActionBarPetCommand::OPCODE => Self::ActionBarPetCommand(ActionBarPetCommand::decode(&mut r)?),
            InboundPregameEnvelope::OPCODE => Self::InboundPregameEnvelope(InboundPregameEnvelope::decode(&mut r)?),
            ItemTraders::OPCODE => Self::ItemTraders(ItemTraders::decode(&mut r)?),
            LogoutUpdate::OPCODE => Self::LogoutUpdate(LogoutUpdate::decode(&mut r)?),
            CastIndexedAction::OPCODE => Self::CastIndexedAction(CastIndexedAction::decode(&mut r)?),
            ActivateTarget::OPCODE => Self::ActivateTarget(ActivateTarget::decode(&mut r)?),
            ActivateUnit::OPCODE => Self::ActivateUnit(ActivateUnit::decode(&mut r)?),
            CastTableSpell::OPCODE => Self::CastTableSpell(CastTableSpell::decode(&mut r)?),
            CastAbilitySlot::OPCODE => Self::CastAbilitySlot(CastAbilitySlot::decode(&mut r)?),
            CastAbilitySlotAtPosition::OPCODE => Self::CastAbilitySlotAtPosition(CastAbilitySlotAtPosition::decode(&mut r)?),
            CastSpell::OPCODE => Self::CastSpell(CastSpell::decode(&mut r)?),
            WorldEntryPrepare::OPCODE => Self::WorldEntryPrepare(WorldEntryPrepare::decode(&mut r)?),
            AchievementList::OPCODE => Self::AchievementList(AchievementList::decode(&mut r)?),
            AchievementUpdate::OPCODE => Self::AchievementUpdate(AchievementUpdate::decode(&mut r)?),
            ItemCreatedFloater::OPCODE => Self::ItemCreatedFloater(ItemCreatedFloater::decode(&mut r)?),
            RequestActionSetChanges::OPCODE => Self::RequestActionSetChanges(RequestActionSetChanges::decode(&mut r)?),
            ActionSetCacheClear::OPCODE => Self::ActionSetCacheClear(ActionSetCacheClear::decode(&mut r)?),
            ActivateUnitNoSpell::OPCODE => Self::ActivateUnitNoSpell(ActivateUnitNoSpell::decode(&mut r)?),
            BankQuickMoveRequest::OPCODE => Self::BankQuickMoveRequest(BankQuickMoveRequest::decode(&mut r)?),
            FriendshipSetLock::OPCODE => Self::FriendshipSetLock(FriendshipSetLock::decode(&mut r)?),
            BuybackItemAdded::OPCODE => Self::BuybackItemAdded(BuybackItemAdded::decode(&mut r)?),
            VendorBuyback::OPCODE => Self::VendorBuyback(VendorBuyback::decode(&mut r)?),
            BuybackItemList::OPCODE => Self::BuybackItemList(BuybackItemList::decode(&mut r)?),
            BuybackItemRemoved::OPCODE => Self::BuybackItemRemoved(BuybackItemRemoved::decode(&mut r)?),
            VendorBuy::OPCODE => Self::VendorBuy(VendorBuy::decode(&mut r)?),
            LogoutRequest::OPCODE => Self::LogoutRequest(LogoutRequest::decode(&mut r)?),
            LogoutConfirm::OPCODE => Self::LogoutConfirm(LogoutConfirm::decode(&mut r)?),
            DuelCancelWarning::OPCODE => Self::DuelCancelWarning(DuelCancelWarning::decode(&mut r)?),
            StunBreakoutInput::OPCODE => Self::StunBreakoutInput(StunBreakoutInput::decode(&mut r)?),
            StunBreakoutDirection::OPCODE => Self::StunBreakoutDirection(StunBreakoutDirection::decode(&mut r)?),
            ChallengeActionRequest::OPCODE => Self::ChallengeActionRequest(ChallengeActionRequest::decode(&mut r)?),
            ChallengeEventNotify::OPCODE => Self::ChallengeEventNotify(ChallengeEventNotify::decode(&mut r)?),
            ChallengeStateList::OPCODE => Self::ChallengeStateList(ChallengeStateList::decode(&mut r)?),
            SetResidencePrivacy::OPCODE => Self::SetResidencePrivacy(SetResidencePrivacy::decode(&mut r)?),
            CloseInstanceSettings::OPCODE => Self::CloseInstanceSettings(CloseInstanceSettings::decode(&mut r)?),
            ClientOptionFlags::OPCODE => Self::ClientOptionFlags(ClientOptionFlags::decode(&mut r)?),
            PublicEventEnd::OPCODE => Self::PublicEventEnd(PublicEventEnd::decode(&mut r)?),
            ConvertResource::OPCODE => Self::ConvertResource(ConvertResource::decode(&mut r)?),
            CostumeUpdate::OPCODE => Self::CostumeUpdate(CostumeUpdate::decode(&mut r)?),
            CostumeList::OPCODE => Self::CostumeList(CostumeList::decode(&mut r)?),
            CharacterCreateResult::OPCODE => Self::CharacterCreateResult(CharacterCreateResult::decode(&mut r)?),
            LootCurrencyNotice::OPCODE => Self::LootCurrencyNotice(LootCurrencyNotice::decode(&mut r)?),
            Dash::OPCODE => Self::Dash(Dash::decode(&mut r)?),
            ZoneCompletionSnapshot::OPCODE => Self::ZoneCompletionSnapshot(ZoneCompletionSnapshot::decode(&mut r)?),
            ZoneCompletionUpdate::OPCODE => Self::ZoneCompletionUpdate(ZoneCompletionUpdate::decode(&mut r)?),
            ZoneCompletionJournalUpdate::OPCODE => Self::ZoneCompletionJournalUpdate(ZoneCompletionJournalUpdate::decode(&mut r)?),
            HeldKeyReport::OPCODE => Self::HeldKeyReport(HeldKeyReport::decode(&mut r)?),
            TargetPlayerResurrectCast::OPCODE => Self::TargetPlayerResurrectCast(TargetPlayerResurrectCast::decode(&mut r)?),
            CharacterDeleteResult::OPCODE => Self::CharacterDeleteResult(CharacterDeleteResult::decode(&mut r)?),
            CharacterDisabled::OPCODE => Self::CharacterDisabled(CharacterDisabled::decode(&mut r)?),
            DuelAccept::OPCODE => Self::DuelAccept(DuelAccept::decode(&mut r)?),
            DuelDecline::OPCODE => Self::DuelDecline(DuelDecline::decode(&mut r)?),
            DuelForfeit::OPCODE => Self::DuelForfeit(DuelForfeit::decode(&mut r)?),
            DuelErrorNotify::OPCODE => Self::DuelErrorNotify(DuelErrorNotify::decode(&mut r)?),
            DuelInitiate::OPCODE => Self::DuelInitiate(DuelInitiate::decode(&mut r)?),
            ScanBotDismiss::OPCODE => Self::ScanBotDismiss(ScanBotDismiss::decode(&mut r)?),
            WorldSettings::OPCODE => Self::WorldSettings(WorldSettings::decode(&mut r)?),
            WorldLoaded::OPCODE => Self::WorldLoaded(WorldLoaded::decode(&mut r)?),
            PathNodeActivate::OPCODE => Self::PathNodeActivate(PathNodeActivate::decode(&mut r)?),
            PowerMapCollected::OPCODE => Self::PowerMapCollected(PowerMapCollected::decode(&mut r)?),
            PowerMapStarted::OPCODE => Self::PowerMapStarted(PowerMapStarted::decode(&mut r)?),
            PowerMapEntered::OPCODE => Self::PowerMapEntered(PowerMapEntered::decode(&mut r)?),
            PowerMapExited::OPCODE => Self::PowerMapExited(PowerMapExited::decode(&mut r)?),
            PowerMapFailed::OPCODE => Self::PowerMapFailed(PowerMapFailed::decode(&mut r)?),
            PowerMapStartRequest::OPCODE => Self::PowerMapStartRequest(PowerMapStartRequest::decode(&mut r)?),
            PowerMapWaiting::OPCODE => Self::PowerMapWaiting(PowerMapWaiting::decode(&mut r)?),
            FallReport::OPCODE => Self::FallReport(FallReport::decode(&mut r)?),
            BelowWorldReport::OPCODE => Self::BelowWorldReport(BelowWorldReport::decode(&mut r)?),
            CharacterFlagsUpdate::OPCODE => Self::CharacterFlagsUpdate(CharacterFlagsUpdate::decode(&mut r)?),
            TaxiTravel::OPCODE => Self::TaxiTravel(TaxiTravel::decode(&mut r)?),
            GenericError::OPCODE => Self::GenericError(GenericError::decode(&mut r)?),
            HazardNotify::OPCODE => Self::HazardNotify(HazardNotify::decode(&mut r)?),
            HazardStateUpdate::OPCODE => Self::HazardStateUpdate(HazardStateUpdate::decode(&mut r)?),
            HazardRegionMarkersUpdate::OPCODE => Self::HazardRegionMarkersUpdate(HazardRegionMarkersUpdate::decode(&mut r)?),
            HousingIdentifiers::OPCODE => Self::HousingIdentifiers(HousingIdentifiers::decode(&mut r)?),
            GenericErrorForUnit::OPCODE => Self::GenericErrorForUnit(GenericErrorForUnit::decode(&mut r)?),
            ItemAdd::OPCODE => Self::ItemAdd(ItemAdd::decode(&mut r)?),
            PublicEventJoin::OPCODE => Self::PublicEventJoin(PublicEventJoin::decode(&mut r)?),
            PublicEventLeave::OPCODE => Self::PublicEventLeave(PublicEventLeave::decode(&mut r)?),
            DuelLeftArea::OPCODE => Self::DuelLeftArea(DuelLeftArea::decode(&mut r)?),
            CreateOptionList::OPCODE => Self::CreateOptionList(CreateOptionList::decode(&mut r)?),
            CharacterList::OPCODE => Self::CharacterList(CharacterList::decode(&mut r)?),
            LootBindCheck::OPCODE => Self::LootBindCheck(LootBindCheck::decode(&mut r)?),
            MailDelete::OPCODE => Self::MailDelete(MailDelete::decode(&mut r)?),
            MailMarkRead::OPCODE => Self::MailMarkRead(MailMarkRead::decode(&mut r)?),
            MailPayCod::OPCODE => Self::MailPayCod(MailPayCod::decode(&mut r)?),
            MailReturn::OPCODE => Self::MailReturn(MailReturn::decode(&mut r)?),
            MailTakeAll::OPCODE => Self::MailTakeAll(MailTakeAll::decode(&mut r)?),
            MailTakeAttachment::OPCODE => Self::MailTakeAttachment(MailTakeAttachment::decode(&mut r)?),
            MailTakeMoney::OPCODE => Self::MailTakeMoney(MailTakeMoney::decode(&mut r)?),
            MountUnlocked::OPCODE => Self::MountUnlocked(MountUnlocked::decode(&mut r)?),
            ItemToSupplySatchel::OPCODE => Self::ItemToSupplySatchel(ItemToSupplySatchel::decode(&mut r)?),
            PetCustomizationSnapshot::OPCODE => Self::PetCustomizationSnapshot(PetCustomizationSnapshot::decode(&mut r)?),
            PetCustomizationUpdate::OPCODE => Self::PetCustomizationUpdate(PetCustomizationUpdate::decode(&mut r)?),
            PublicEventObjectiveSnapshot::OPCODE => Self::PublicEventObjectiveSnapshot(PublicEventObjectiveSnapshot::decode(&mut r)?),
            PublicEventObjectiveStateUpdate::OPCODE => Self::PublicEventObjectiveStateUpdate(PublicEventObjectiveStateUpdate::decode(&mut r)?),
            PublicEventAuxValueUpdate::OPCODE => Self::PublicEventAuxValueUpdate(PublicEventAuxValueUpdate::decode(&mut r)?),
            PublicEventTimerUpdate::OPCODE => Self::PublicEventTimerUpdate(PublicEventTimerUpdate::decode(&mut r)?),
            PublicEventSelfStatsUpdate::OPCODE => Self::PublicEventSelfStatsUpdate(PublicEventSelfStatsUpdate::decode(&mut r)?),
            PublicEventSingleStatUpdate::OPCODE => Self::PublicEventSingleStatUpdate(PublicEventSingleStatUpdate::decode(&mut r)?),
            RealmTransfer::OPCODE => Self::RealmTransfer(RealmTransfer::decode(&mut r)?),
            ItemRemove::OPCODE => Self::ItemRemove(ItemRemove::decode(&mut r)?),
            ItemDeleteRequest::OPCODE => Self::ItemDeleteRequest(ItemDeleteRequest::decode(&mut r)?),
            AbilityItemRemove::OPCODE => Self::AbilityItemRemove(AbilityItemRemove::decode(&mut r)?),
            CharacterRenameResult::OPCODE => Self::CharacterRenameResult(CharacterRenameResult::decode(&mut r)?),
            VendorRepair::OPCODE => Self::VendorRepair(VendorRepair::decode(&mut r)?),
            CorpseLootInteractRequest::OPCODE => Self::CorpseLootInteractRequest(CorpseLootInteractRequest::decode(&mut r)?),
            LootRequest::OPCODE => Self::LootRequest(LootRequest::decode(&mut r)?),
            RespecAmps::OPCODE => Self::RespecAmps(RespecAmps::decode(&mut r)?),
            AmpRespecResult::OPCODE => Self::AmpRespecResult(AmpRespecResult::decode(&mut r)?),
            InstanceResetError::OPCODE => Self::InstanceResetError(InstanceResetError::decode(&mut r)?),
            InstanceResetSingleResult::OPCODE => Self::InstanceResetSingleResult(InstanceResetSingleResult::decode(&mut r)?),
            ResurrectRequest::OPCODE => Self::ResurrectRequest(ResurrectRequest::decode(&mut r)?),
            CasterResurrectedPlayer::OPCODE => Self::CasterResurrectedPlayer(CasterResurrectedPlayer::decode(&mut r)?),
            KnockdownBreak::OPCODE => Self::KnockdownBreak(KnockdownBreak::decode(&mut r)?),
            LootRollChoice::OPCODE => Self::LootRollChoice(LootRollChoice::decode(&mut r)?),
            ItemSalvageRequest::OPCODE => Self::ItemSalvageRequest(ItemSalvageRequest::decode(&mut r)?),
            ScanBotAction::OPCODE => Self::ScanBotAction(ScanBotAction::decode(&mut r)?),
            CharacterSelectFail::OPCODE => Self::CharacterSelectFail(CharacterSelectFail::decode(&mut r)?),
            SelectInstanceSettings::OPCODE => Self::SelectInstanceSettings(SelectInstanceSettings::decode(&mut r)?),
            InstanceSettingsDialog::OPCODE => Self::InstanceSettingsDialog(InstanceSettingsDialog::decode(&mut r)?),
            VendorSell::OPCODE => Self::VendorSell(VendorSell::decode(&mut r)?),
            VendorSellJunk::OPCODE => Self::VendorSellJunk(VendorSellJunk::decode(&mut r)?),
            MailSend::OPCODE => Self::MailSend(MailSend::decode(&mut r)?),
            AbilityPoints::OPCODE => Self::AbilityPoints(AbilityPoints::decode(&mut r)?),
            ActionBarShortcutSet::OPCODE => Self::ActionBarShortcutSet(ActionBarShortcutSet::decode(&mut r)?),
            ActionBarShortcutDynamic::OPCODE => Self::ActionBarShortcutDynamic(ActionBarShortcutDynamic::decode(&mut r)?),
            ActionBarShortcutBar::OPCODE => Self::ActionBarShortcutBar(ActionBarShortcutBar::decode(&mut r)?),
            BindPointSet::OPCODE => Self::BindPointSet(BindPointSet::decode(&mut r)?),
            SetIgnoreDuelRequests::OPCODE => Self::SetIgnoreDuelRequests(SetIgnoreDuelRequests::decode(&mut r)?),
            SetSpec::OPCODE => Self::SetSpec(SetSpec::decode(&mut r)?),
            SpecChanged::OPCODE => Self::SpecChanged(SpecChanged::decode(&mut r)?),
            ContextSpellShortcut::OPCODE => Self::ContextSpellShortcut(ContextSpellShortcut::decode(&mut r)?),
            SetWeaponSheathed::OPCODE => Self::SetWeaponSheathed(SetWeaponSheathed::decode(&mut r)?),
            TutorialPopup::OPCODE => Self::TutorialPopup(TutorialPopup::decode(&mut r)?),
            AbilityUpdate::OPCODE => Self::AbilityUpdate(AbilityUpdate::decode(&mut r)?),
            ItemSplitRequest::OPCODE => Self::ItemSplitRequest(ItemSplitRequest::decode(&mut r)?),
            ItemStackCount::OPCODE => Self::ItemStackCount(ItemStackCount::decode(&mut r)?),
            ScanBotSummon::OPCODE => Self::ScanBotSummon(ScanBotSummon::decode(&mut r)?),
            ItemMoveRequest::OPCODE => Self::ItemMoveRequest(ItemMoveRequest::decode(&mut r)?),
            ItemFromSupplySatchel::OPCODE => Self::ItemFromSupplySatchel(ItemFromSupplySatchel::decode(&mut r)?),
            TargetUnitChanged::OPCODE => Self::TargetUnitChanged(TargetUnitChanged::decode(&mut r)?),
            TaxiNodeUnlocked::OPCODE => Self::TaxiNodeUnlocked(TaxiNodeUnlocked::decode(&mut r)?),
            TaxiNodesCleared::OPCODE => Self::TaxiNodesCleared(TaxiNodesCleared::decode(&mut r)?),
            TaxiNodeList::OPCODE => Self::TaxiNodeList(TaxiNodeList::decode(&mut r)?),
            UnitTitleUpdate::OPCODE => Self::UnitTitleUpdate(UnitTitleUpdate::decode(&mut r)?),
            CharacterTitleChange::OPCODE => Self::CharacterTitleChange(CharacterTitleChange::decode(&mut r)?),
            CharacterTitleList::OPCODE => Self::CharacterTitleList(CharacterTitleList::decode(&mut r)?),
            P2PTradeAcceptInvite::OPCODE => Self::P2PTradeAcceptInvite(P2PTradeAcceptInvite::decode(&mut r)?),
            P2PTradeAddItem::OPCODE => Self::P2PTradeAddItem(P2PTradeAddItem::decode(&mut r)?),
            P2PTradeItemAdded::OPCODE => Self::P2PTradeItemAdded(P2PTradeItemAdded::decode(&mut r)?),
            P2PTradeCancel::OPCODE => Self::P2PTradeCancel(P2PTradeCancel::decode(&mut r)?),
            P2PTradeCommitToggle::OPCODE => Self::P2PTradeCommitToggle(P2PTradeCommitToggle::decode(&mut r)?),
            P2PTradeDeclineInvite::OPCODE => Self::P2PTradeDeclineInvite(P2PTradeDeclineInvite::decode(&mut r)?),
            P2PTradeInitiate::OPCODE => Self::P2PTradeInitiate(P2PTradeInitiate::decode(&mut r)?),
            P2PTradeInvite::OPCODE => Self::P2PTradeInvite(P2PTradeInvite::decode(&mut r)?),
            P2PTradeRemoveItem::OPCODE => Self::P2PTradeRemoveItem(P2PTradeRemoveItem::decode(&mut r)?),
            P2PTradeItemRemoved::OPCODE => Self::P2PTradeItemRemoved(P2PTradeItemRemoved::decode(&mut r)?),
            P2PTradeResult::OPCODE => Self::P2PTradeResult(P2PTradeResult::decode(&mut r)?),
            P2PTradeSetMoney::OPCODE => Self::P2PTradeSetMoney(P2PTradeSetMoney::decode(&mut r)?),
            P2PTradeMoneyChange::OPCODE => Self::P2PTradeMoneyChange(P2PTradeMoneyChange::decode(&mut r)?),
            SupplySatchelCount::OPCODE => Self::SupplySatchelCount(SupplySatchelCount::decode(&mut r)?),
            AssignLocalPlayer::OPCODE => Self::AssignLocalPlayer(AssignLocalPlayer::decode(&mut r)?),
            ActionSet::OPCODE => Self::ActionSet(ActionSet::decode(&mut r)?),
            StanceChanged::OPCODE => Self::StanceChanged(StanceChanged::decode(&mut r)?),
            AbilityBook::OPCODE => Self::AbilityBook(AbilityBook::decode(&mut r)?),
            AmpPowerUpdate::OPCODE => Self::AmpPowerUpdate(AmpPowerUpdate::decode(&mut r)?),
            CommitAmpSpec::OPCODE => Self::CommitAmpSpec(CommitAmpSpec::decode(&mut r)?),
            AmpList::OPCODE => Self::AmpList(AmpList::decode(&mut r)?),
            ReputationChange::OPCODE => Self::ReputationChange(ReputationChange::decode(&mut r)?),
            ItemDurability::OPCODE => Self::ItemDurability(ItemDurability::decode(&mut r)?),
            PathXp::OPCODE => Self::PathXp(PathXp::decode(&mut r)?),
            ResurrectOptions::OPCODE => Self::ResurrectOptions(ResurrectOptions::decode(&mut r)?),
            ExperienceGained::OPCODE => Self::ExperienceGained(ExperienceGained::decode(&mut r)?),
            LootVacuumRequest::OPCODE => Self::LootVacuumRequest(LootVacuumRequest::decode(&mut r)?),
            DismountRequest::OPCODE => Self::DismountRequest(DismountRequest::decode(&mut r)?),
            VehicleBoardRequest::OPCODE => Self::VehicleBoardRequest(VehicleBoardRequest::decode(&mut r)?),
            PlayerControlState::OPCODE => Self::PlayerControlState(PlayerControlState::decode(&mut r)?),
            MapZoneExploreBitmap::OPCODE => Self::MapZoneExploreBitmap(MapZoneExploreBitmap::decode(&mut r)?),
            ChatChannelAction::OPCODE => Self::ChatChannelAction(ChatChannelAction::decode(&mut r)?),
            ChatChannelMemberFlags::OPCODE => Self::ChatChannelMemberFlags(ChatChannelMemberFlags::decode(&mut r)?),
            ChatChannelJoinResult::OPCODE => Self::ChatChannelJoinResult(ChatChannelJoinResult::decode(&mut r)?),
            ChatChannelJoined::OPCODE => Self::ChatChannelJoined(ChatChannelJoined::decode(&mut r)?),
            ChatChannelLeft::OPCODE => Self::ChatChannelLeft(ChatChannelLeft::decode(&mut r)?),
            ChatChannelMemberList::OPCODE => Self::ChatChannelMemberList(ChatChannelMemberList::decode(&mut r)?),
            ChatMessageAccepted::OPCODE => Self::ChatMessageAccepted(ChatMessageAccepted::decode(&mut r)?),
            ChatSend::OPCODE => Self::ChatSend(ChatSend::decode(&mut r)?),
            ChatSystemTextId::OPCODE => Self::ChatSystemTextId(ChatSystemTextId::decode(&mut r)?),
            ChatMessage::OPCODE => Self::ChatMessage(ChatMessage::decode(&mut r)?),
            ChatSystemText::OPCODE => Self::ChatSystemText(ChatSystemText::decode(&mut r)?),
            ChatResult::OPCODE => Self::ChatResult(ChatResult::decode(&mut r)?),
            ChatWhisperSend::OPCODE => Self::ChatWhisperSend(ChatWhisperSend::decode(&mut r)?),
            ChatWhisperFailed::OPCODE => Self::ChatWhisperFailed(ChatWhisperFailed::decode(&mut r)?),
            ChatZoneChanged::OPCODE => Self::ChatZoneChanged(ChatZoneChanged::decode(&mut r)?),
            CinematicStart::OPCODE => Self::CinematicStart(CinematicStart::decode(&mut r)?),
            CinematicActorAttach::OPCODE => Self::CinematicActorAttach(CinematicActorAttach::decode(&mut r)?),
            CinematicAudioListener::OPCODE => Self::CinematicAudioListener(CinematicAudioListener::decode(&mut r)?),
            CinematicCameraAttach::OPCODE => Self::CinematicCameraAttach(CinematicCameraAttach::decode(&mut r)?),
            CinematicCameraVector::OPCODE => Self::CinematicCameraVector(CinematicCameraVector::decode(&mut r)?),
            CinematicCameraSpline::OPCODE => Self::CinematicCameraSpline(CinematicCameraSpline::decode(&mut r)?),
            CinematicCameraTransition::OPCODE => Self::CinematicCameraTransition(CinematicCameraTransition::decode(&mut r)?),
            CinematicCameraUnit::OPCODE => Self::CinematicCameraUnit(CinematicCameraUnit::decode(&mut r)?),
            CinematicCamera::OPCODE => Self::CinematicCamera(CinematicCamera::decode(&mut r)?),
            CinematicWorldInput::OPCODE => Self::CinematicWorldInput(CinematicWorldInput::decode(&mut r)?),
            CinematicFullScreenEffect::OPCODE => Self::CinematicFullScreenEffect(CinematicFullScreenEffect::decode(&mut r)?),
            CinematicClientMissile::OPCODE => Self::CinematicClientMissile(CinematicClientMissile::decode(&mut r)?),
            CinematicVisualEffect::OPCODE => Self::CinematicVisualEffect(CinematicVisualEffect::decode(&mut r)?),
            CinematicActorDestroy::OPCODE => Self::CinematicActorDestroy(CinematicActorDestroy::decode(&mut r)?),
            CinematicActorDetach::OPCODE => Self::CinematicActorDetach(CinematicActorDetach::decode(&mut r)?),
            CinematicExitRelease::OPCODE => Self::CinematicExitRelease(CinematicExitRelease::decode(&mut r)?),
            CinematicActorVisibility::OPCODE => Self::CinematicActorVisibility(CinematicActorVisibility::decode(&mut r)?),
            CinematicGameCameraAngles::OPCODE => Self::CinematicGameCameraAngles(CinematicGameCameraAngles::decode(&mut r)?),
            CinematicHold::OPCODE => Self::CinematicHold(CinematicHold::decode(&mut r)?),
            CinematicFullScreenEffectEnd::OPCODE => Self::CinematicFullScreenEffectEnd(CinematicFullScreenEffectEnd::decode(&mut r)?),
            CinematicClientMissileEnd::OPCODE => Self::CinematicClientMissileEnd(CinematicClientMissileEnd::decode(&mut r)?),
            CinematicVisualEffectEnd::OPCODE => Self::CinematicVisualEffectEnd(CinematicVisualEffectEnd::decode(&mut r)?),
            CinematicTimelineOffset::OPCODE => Self::CinematicTimelineOffset(CinematicTimelineOffset::decode(&mut r)?),
            CinematicScene::OPCODE => Self::CinematicScene(CinematicScene::decode(&mut r)?),
            CinematicActor::OPCODE => Self::CinematicActor(CinematicActor::decode(&mut r)?),
            CinematicStoryPanelHide::OPCODE => Self::CinematicStoryPanelHide(CinematicStoryPanelHide::decode(&mut r)?),
            CinematicText::OPCODE => Self::CinematicText(CinematicText::decode(&mut r)?),
            CinematicAmbientEffects::OPCODE => Self::CinematicAmbientEffects(CinematicAmbientEffects::decode(&mut r)?),
            CinematicImmediateAngles::OPCODE => Self::CinematicImmediateAngles(CinematicImmediateAngles::decode(&mut r)?),
            CinematicEndNow::OPCODE => Self::CinematicEndNow(CinematicEndNow::decode(&mut r)?),
            CinematicLetterbox::OPCODE => Self::CinematicLetterbox(CinematicLetterbox::decode(&mut r)?),
            CinematicActorSpline::OPCODE => Self::CinematicActorSpline(CinematicActorSpline::decode(&mut r)?),
            CinematicActorAngle::OPCODE => Self::CinematicActorAngle(CinematicActorAngle::decode(&mut r)?),
            CinematicActorMode::OPCODE => Self::CinematicActorMode(CinematicActorMode::decode(&mut r)?),
            CinematicBegin::OPCODE => Self::CinematicBegin(CinematicBegin::decode(&mut r)?),
            ClaimPendingItemGroup::OPCODE => Self::ClaimPendingItemGroup(ClaimPendingItemGroup::decode(&mut r)?),
            InteractionClose::OPCODE => Self::InteractionClose(InteractionClose::decode(&mut r)?),
            PregameKeepAlive::OPCODE => Self::PregameKeepAlive(PregameKeepAlive::decode(&mut r)?),
            EncryptedEnvelope::OPCODE => Self::EncryptedEnvelope(EncryptedEnvelope::decode(&mut r)?),
            CombatLog::OPCODE => Self::CombatLog(CombatLog::decode(&mut r)?),
            CostumeSaveRequest::OPCODE => Self::CostumeSaveRequest(CostumeSaveRequest::decode(&mut r)?),
            SetActiveCostumeIndex::OPCODE => Self::SetActiveCostumeIndex(SetActiveCostumeIndex::decode(&mut r)?),
            CostumeSaveResult::OPCODE => Self::CostumeSaveResult(CostumeSaveResult::decode(&mut r)?),
            CostumeItemUnlockSingleResult::OPCODE => Self::CostumeItemUnlockSingleResult(CostumeItemUnlockSingleResult::decode(&mut r)?),
            CostumeUnlockedItemsSnapshot::OPCODE => Self::CostumeUnlockedItemsSnapshot(CostumeUnlockedItemsSnapshot::decode(&mut r)?),
            CharacterCreate::OPCODE => Self::CharacterCreate(CharacterCreate::decode(&mut r)?),
            PlainEnvelope::OPCODE => Self::PlainEnvelope(PlainEnvelope::decode(&mut r)?),
            CharacterInitialize::OPCODE => Self::CharacterInitialize(CharacterInitialize::decode(&mut r)?),
            RegisterWorldUnit::OPCODE => Self::RegisterWorldUnit(RegisterWorldUnit::decode(&mut r)?),
            AccountStatus::OPCODE => Self::AccountStatus(AccountStatus::decode(&mut r)?),
            CharacterDelete::OPCODE => Self::CharacterDelete(CharacterDelete::decode(&mut r)?),
            UnitDestroy::OPCODE => Self::UnitDestroy(UnitDestroy::decode(&mut r)?),
            DialogOpened::OPCODE => Self::DialogOpened(DialogOpened::decode(&mut r)?),
            DialogStart::OPCODE => Self::DialogStart(DialogStart::decode(&mut r)?),
            DialogEnd::OPCODE => Self::DialogEnd(DialogEnd::decode(&mut r)?),
            ServerLuaEvent::OPCODE => Self::ServerLuaEvent(ServerLuaEvent::decode(&mut r)?),
            QuestAbandon::OPCODE => Self::QuestAbandon(QuestAbandon::decode(&mut r)?),
            QuestAccept::OPCODE => Self::QuestAccept(QuestAccept::decode(&mut r)?),
            QuestState::OPCODE => Self::QuestState(QuestState::decode(&mut r)?),
            QuestComplete::OPCODE => Self::QuestComplete(QuestComplete::decode(&mut r)?),
            QuestIgnore::OPCODE => Self::QuestIgnore(QuestIgnore::decode(&mut r)?),
            QuestInit::OPCODE => Self::QuestInit(QuestInit::decode(&mut r)?),
            QuestMentioned::OPCODE => Self::QuestMentioned(QuestMentioned::decode(&mut r)?),
            QuestObjectiveProgress::OPCODE => Self::QuestObjectiveProgress(QuestObjectiveProgress::decode(&mut r)?),
            QuestPeriodicReset::OPCODE => Self::QuestPeriodicReset(QuestPeriodicReset::decode(&mut r)?),
            QuestShareOffer::OPCODE => Self::QuestShareOffer(QuestShareOffer::decode(&mut r)?),
            QuestTrack::OPCODE => Self::QuestTrack(QuestTrack::decode(&mut r)?),
            QuestRetry::OPCODE => Self::QuestRetry(QuestRetry::decode(&mut r)?),
            EnterWorldHandoff::OPCODE => Self::EnterWorldHandoff(EnterWorldHandoff::decode(&mut r)?),
            Emote::OPCODE => Self::Emote(Emote::decode(&mut r)?),
            UnitEmote::OPCODE => Self::UnitEmote(UnitEmote::decode(&mut r)?),
            CostumeForgetUnlockedItem::OPCODE => Self::CostumeForgetUnlockedItem(CostumeForgetUnlockedItem::decode(&mut r)?),
            WorldEnvelope::OPCODE => Self::WorldEnvelope(WorldEnvelope::decode(&mut r)?),
            FriendshipAddByIdentity::OPCODE => Self::FriendshipAddByIdentity(FriendshipAddByIdentity::decode(&mut r)?),
            FriendshipAddByName::OPCODE => Self::FriendshipAddByName(FriendshipAddByName::decode(&mut r)?),
            FriendshipAdded::OPCODE => Self::FriendshipAdded(FriendshipAdded::decode(&mut r)?),
            FriendshipInvitesSnapshot::OPCODE => Self::FriendshipInvitesSnapshot(FriendshipInvitesSnapshot::decode(&mut r)?),
            FriendshipInviteRemoved::OPCODE => Self::FriendshipInviteRemoved(FriendshipInviteRemoved::decode(&mut r)?),
            FriendshipInviteRespond::OPCODE => Self::FriendshipInviteRespond(FriendshipInviteRespond::decode(&mut r)?),
            FriendshipInvitesMarkSeen::OPCODE => Self::FriendshipInvitesMarkSeen(FriendshipInvitesMarkSeen::decode(&mut r)?),
            FriendshipSnapshot::OPCODE => Self::FriendshipSnapshot(FriendshipSnapshot::decode(&mut r)?),
            FriendshipRemoveByIdentity::OPCODE => Self::FriendshipRemoveByIdentity(FriendshipRemoveByIdentity::decode(&mut r)?),
            FriendshipRemoveByName::OPCODE => Self::FriendshipRemoveByName(FriendshipRemoveByName::decode(&mut r)?),
            FriendshipRemoved::OPCODE => Self::FriendshipRemoved(FriendshipRemoved::decode(&mut r)?),
            FriendshipResult::OPCODE => Self::FriendshipResult(FriendshipResult::decode(&mut r)?),
            FriendshipOnlineStatusUpdate::OPCODE => Self::FriendshipOnlineStatusUpdate(FriendshipOnlineStatusUpdate::decode(&mut r)?),
            FortunesFlipCardRequest::OPCODE => Self::FortunesFlipCardRequest(FortunesFlipCardRequest::decode(&mut r)?),
            FortunesCardFlipUpdate::OPCODE => Self::FortunesCardFlipUpdate(FortunesCardFlipUpdate::decode(&mut r)?),
            FortunesErrorOrStatus::OPCODE => Self::FortunesErrorOrStatus(FortunesErrorOrStatus::decode(&mut r)?),
            FortunesSessionAndDrawResult::OPCODE => Self::FortunesSessionAndDrawResult(FortunesSessionAndDrawResult::decode(&mut r)?),
            FortunesLootPoolSnapshot::OPCODE => Self::FortunesLootPoolSnapshot(FortunesLootPoolSnapshot::decode(&mut r)?),
            FortunesOpenSessionRequest::OPCODE => Self::FortunesOpenSessionRequest(FortunesOpenSessionRequest::decode(&mut r)?),
            FortunesSpendCoinRequest::OPCODE => Self::FortunesSpendCoinRequest(FortunesSpendCoinRequest::decode(&mut r)?),
            RealmRedirect::OPCODE => Self::RealmRedirect(RealmRedirect::decode(&mut r)?),
            InboundWorldEnvelope::OPCODE => Self::InboundWorldEnvelope(InboundWorldEnvelope::decode(&mut r)?),
            RealmBroadcast::OPCODE => Self::RealmBroadcast(RealmBroadcast::decode(&mut r)?),
            LoginBlob::OPCODE => Self::LoginBlob(LoginBlob::decode(&mut r)?),
            GroupMemberAdded::OPCODE => Self::GroupMemberAdded(GroupMemberAdded::decode(&mut r)?),
            GroupSetFlags::OPCODE => Self::GroupSetFlags(GroupSetFlags::decode(&mut r)?),
            GroupSetMemberFlags::OPCODE => Self::GroupSetMemberFlags(GroupSetMemberFlags::decode(&mut r)?),
            GroupFlagsChanged::OPCODE => Self::GroupFlagsChanged(GroupFlagsChanged::decode(&mut r)?),
            GroupSetInstanceDifficulty::OPCODE => Self::GroupSetInstanceDifficulty(GroupSetInstanceDifficulty::decode(&mut r)?),
            GroupInvite::OPCODE => Self::GroupInvite(GroupInvite::decode(&mut r)?),
            GroupInviteResponse::OPCODE => Self::GroupInviteResponse(GroupInviteResponse::decode(&mut r)?),
            GroupInviteResult::OPCODE => Self::GroupInviteResult(GroupInviteResult::decode(&mut r)?),
            GroupInvited::OPCODE => Self::GroupInvited(GroupInvited::decode(&mut r)?),
            GroupJoined::OPCODE => Self::GroupJoined(GroupJoined::decode(&mut r)?),
            GroupKick::OPCODE => Self::GroupKick(GroupKick::decode(&mut r)?),
            GroupLeave::OPCODE => Self::GroupLeave(GroupLeave::decode(&mut r)?),
            GroupLeft::OPCODE => Self::GroupLeft(GroupLeft::decode(&mut r)?),
            GroupSetLootRules::OPCODE => Self::GroupSetLootRules(GroupSetLootRules::decode(&mut r)?),
            GroupLootRulesChanged::OPCODE => Self::GroupLootRulesChanged(GroupLootRulesChanged::decode(&mut r)?),
            GroupSetTargetMarker::OPCODE => Self::GroupSetTargetMarker(GroupSetTargetMarker::decode(&mut r)?),
            GroupMemberFlagsChanged::OPCODE => Self::GroupMemberFlagsChanged(GroupMemberFlagsChanged::decode(&mut r)?),
            GroupActionResult::OPCODE => Self::GroupActionResult(GroupActionResult::decode(&mut r)?),
            GroupPromote::OPCODE => Self::GroupPromote(GroupPromote::decode(&mut r)?),
            GroupLeaderChanged::OPCODE => Self::GroupLeaderChanged(GroupLeaderChanged::decode(&mut r)?),
            GroupReadyCheckStart::OPCODE => Self::GroupReadyCheckStart(GroupReadyCheckStart::decode(&mut r)?),
            GroupReadyCheckStarted::OPCODE => Self::GroupReadyCheckStarted(GroupReadyCheckStarted::decode(&mut r)?),
            GroupMemberRemoved::OPCODE => Self::GroupMemberRemoved(GroupMemberRemoved::decode(&mut r)?),
            GroupTargetMarkerSet::OPCODE => Self::GroupTargetMarkerSet(GroupTargetMarkerSet::decode(&mut r)?),
            QuestShareResponse::OPCODE => Self::QuestShareResponse(QuestShareResponse::decode(&mut r)?),
            QuestShare::OPCODE => Self::QuestShare(QuestShare::decode(&mut r)?),
            QuestShareResult::OPCODE => Self::QuestShareResult(QuestShareResult::decode(&mut r)?),
            GroupMemberStats::OPCODE => Self::GroupMemberStats(GroupMemberStats::decode(&mut r)?),
            GroupMemberPlace::OPCODE => Self::GroupMemberPlace(GroupMemberPlace::decode(&mut r)?),
            GroupMemberPositions::OPCODE => Self::GroupMemberPositions(GroupMemberPositions::decode(&mut r)?),
            AbilityButton::OPCODE => Self::AbilityButton(AbilityButton::decode(&mut r)?),
            HousingPlacedResidences::OPCODE => Self::HousingPlacedResidences(HousingPlacedResidences::decode(&mut r)?),
            HousingDecorRecords::OPCODE => Self::HousingDecorRecords(HousingDecorRecords::decode(&mut r)?),
            HousingResidenceRecords::OPCODE => Self::HousingResidenceRecords(HousingResidenceRecords::decode(&mut r)?),
            HousingPlotRecords::OPCODE => Self::HousingPlotRecords(HousingPlotRecords::decode(&mut r)?),
            HousingDecorPropTransform::OPCODE => Self::HousingDecorPropTransform(HousingDecorPropTransform::decode(&mut r)?),
            DepositDecorItem::OPCODE => Self::DepositDecorItem(DepositDecorItem::decode(&mut r)?),
            RequestCommunityRemoveResidence::OPCODE => Self::RequestCommunityRemoveResidence(RequestCommunityRemoveResidence::decode(&mut r)?),
            CrateAllDecor::OPCODE => Self::CrateAllDecor(CrateAllDecor::decode(&mut r)?),
            HousingUnsent04ED::OPCODE => Self::HousingUnsent04ED(HousingUnsent04ED::decode(&mut r)?),
            DonateDecorToCommunity::OPCODE => Self::DonateDecorToCommunity(DonateDecorToCommunity::decode(&mut r)?),
            HousingHarvestItemsSent::OPCODE => Self::HousingHarvestItemsSent(HousingHarvestItemsSent::decode(&mut r)?),
            HousingNeighborhoodName::OPCODE => Self::HousingNeighborhoodName(HousingNeighborhoodName::decode(&mut r)?),
            HousingUnsent0504::OPCODE => Self::HousingUnsent0504(HousingUnsent0504::decode(&mut r)?),
            HousingNeighborhoodRecords::OPCODE => Self::HousingNeighborhoodRecords(HousingNeighborhoodRecords::decode(&mut r)?),
            HousingNeighborRecords::OPCODE => Self::HousingNeighborRecords(HousingNeighborRecords::decode(&mut r)?),
            HousingPlugCatalog::OPCODE => Self::HousingPlugCatalog(HousingPlugCatalog::decode(&mut r)?),
            ModifyResidenceDecor::OPCODE => Self::ModifyResidenceDecor(ModifyResidenceDecor::decode(&mut r)?),
            UpdateHousingDecor::OPCODE => Self::UpdateHousingDecor(UpdateHousingDecor::decode(&mut r)?),
            UpdateInteriorWallpaper::OPCODE => Self::UpdateInteriorWallpaper(UpdateInteriorWallpaper::decode(&mut r)?),
            SetResidenceOptions::OPCODE => Self::SetResidenceOptions(SetResidenceOptions::decode(&mut r)?),
            UpdateHousingPlug::OPCODE => Self::UpdateHousingPlug(UpdateHousingPlug::decode(&mut r)?),
            InviteHousingNeighbor::OPCODE => Self::InviteHousingNeighbor(InviteHousingNeighbor::decode(&mut r)?),
            AnswerNeighborInvite::OPCODE => Self::AnswerNeighborInvite(AnswerNeighborInvite::decode(&mut r)?),
            HousingNeighborInvite::OPCODE => Self::HousingNeighborInvite(HousingNeighborInvite::decode(&mut r)?),
            EvictHousingNeighbor::OPCODE => Self::EvictHousingNeighbor(EvictHousingNeighbor::decode(&mut r)?),
            HousingNeighborEntry0516::OPCODE => Self::HousingNeighborEntry0516(HousingNeighborEntry0516::decode(&mut r)?),
            SetNeighborPermission::OPCODE => Self::SetNeighborPermission(SetNeighborPermission::decode(&mut r)?),
            HousingNeighborUpdate::OPCODE => Self::HousingNeighborUpdate(HousingNeighborUpdate::decode(&mut r)?),
            HousingPlotDecorCrated::OPCODE => Self::HousingPlotDecorCrated(HousingPlotDecorCrated::decode(&mut r)?),
            HousingUnsent0522::OPCODE => Self::HousingUnsent0522(HousingUnsent0522::decode(&mut r)?),
            HousingUnsent0523::OPCODE => Self::HousingUnsent0523(HousingUnsent0523::decode(&mut r)?),
            RequestPlugCatalog::OPCODE => Self::RequestPlugCatalog(RequestPlugCatalog::decode(&mut r)?),
            HousingCommunitySearchRecords::OPCODE => Self::HousingCommunitySearchRecords(HousingCommunitySearchRecords::decode(&mut r)?),
            HousingResidenceSearchRecords::OPCODE => Self::HousingResidenceSearchRecords(HousingResidenceSearchRecords::decode(&mut r)?),
            RenameResidence::OPCODE => Self::RenameResidence(RenameResidence::decode(&mut r)?),
            RequestHousingPlacedResidences::OPCODE => Self::RequestHousingPlacedResidences(RequestHousingPlacedResidences::decode(&mut r)?),
            RequestCommunityPlacement::OPCODE => Self::RequestCommunityPlacement(RequestCommunityPlacement::decode(&mut r)?),
            RequestRandomCommunityList::OPCODE => Self::RequestRandomCommunityList(RequestRandomCommunityList::decode(&mut r)?),
            RequestRandomResidenceList::OPCODE => Self::RequestRandomResidenceList(RequestRandomResidenceList::decode(&mut r)?),
            RequestReturnHome::OPCODE => Self::RequestReturnHome(RequestReturnHome::decode(&mut r)?),
            HousingUnnamed052F::OPCODE => Self::HousingUnnamed052F(HousingUnnamed052F::decode(&mut r)?),
            VisitHousingResidence::OPCODE => Self::VisitHousingResidence(VisitHousingResidence::decode(&mut r)?),
            HousingResidencePrivilege::OPCODE => Self::HousingResidencePrivilege(HousingResidencePrivilege::decode(&mut r)?),
            HousingResult::OPCODE => Self::HousingResult(HousingResult::decode(&mut r)?),
            SetCommunityPrivacy::OPCODE => Self::SetCommunityPrivacy(SetCommunityPrivacy::decode(&mut r)?),
            BindHousingDecorUnit::OPCODE => Self::BindHousingDecorUnit(BindHousingDecorUnit::decode(&mut r)?),
            HousingPlotPresentationUpdate::OPCODE => Self::HousingPlotPresentationUpdate(HousingPlotPresentationUpdate::decode(&mut r)?),
            SetResidenceEditMode::OPCODE => Self::SetResidenceEditMode(SetResidenceEditMode::decode(&mut r)?),
            InspectUnitRequest::OPCODE => Self::InspectUnitRequest(InspectUnitRequest::decode(&mut r)?),
            InspectUnitResponse::OPCODE => Self::InspectUnitResponse(InspectUnitResponse::decode(&mut r)?),
            ItemFlags::OPCODE => Self::ItemFlags(ItemFlags::decode(&mut r)?),
            ItemSwap::OPCODE => Self::ItemSwap(ItemSwap::decode(&mut r)?),
            ItemMove::OPCODE => Self::ItemMove(ItemMove::decode(&mut r)?),
            ItemOperationError::OPCODE => Self::ItemOperationError(ItemOperationError::decode(&mut r)?),
            ItemInstanceData::OPCODE => Self::ItemInstanceData(ItemInstanceData::decode(&mut r)?),
            ItemMultipliers::OPCODE => Self::ItemMultipliers(ItemMultipliers::decode(&mut r)?),
            ItemSlotValues::OPCODE => Self::ItemSlotValues(ItemSlotValues::decode(&mut r)?),
            InputKeySetRequest::OPCODE => Self::InputKeySetRequest(InputKeySetRequest::decode(&mut r)?),
            LeavePendingRemovalInstance::OPCODE => Self::LeavePendingRemovalInstance(LeavePendingRemovalInstance::decode(&mut r)?),
            SessionAuth::OPCODE => Self::SessionAuth(SessionAuth::decode(&mut r)?),
            LoginFlag::OPCODE => Self::LoginFlag(LoginFlag::decode(&mut r)?),
            LoginRequest::OPCODE => Self::LoginRequest(LoginRequest::decode(&mut r)?),
            LeaveWorld::OPCODE => Self::LeaveWorld(LeaveWorld::decode(&mut r)?),
            CharacterInfoRequest::OPCODE => Self::CharacterInfoRequest(CharacterInfoRequest::decode(&mut r)?),
            CharacterNameReply::OPCODE => Self::CharacterNameReply(CharacterNameReply::decode(&mut r)?),
            CharacterInfoReply::OPCODE => Self::CharacterInfoReply(CharacterInfoReply::decode(&mut r)?),
            MailActionResult::OPCODE => Self::MailActionResult(MailActionResult::decode(&mut r)?),
            MailList::OPCODE => Self::MailList(MailList::decode(&mut r)?),
            MailRemoved::OPCODE => Self::MailRemoved(MailRemoved::decode(&mut r)?),
            MailAttachmentTaken::OPCODE => Self::MailAttachmentTaken(MailAttachmentTaken::decode(&mut r)?),
            MatchingRoleCheckResponse::OPCODE => Self::MatchingRoleCheckResponse(MatchingRoleCheckResponse::decode(&mut r)?),
            LeaveAllQueues::OPCODE => Self::LeaveAllQueues(LeaveAllQueues::decode(&mut r)?),
            LeaveQueue::OPCODE => Self::LeaveQueue(LeaveQueue::decode(&mut r)?),
            LeaveQueueAsGroup::OPCODE => Self::LeaveQueueAsGroup(LeaveQueueAsGroup::decode(&mut r)?),
            MatchReadyCancel::OPCODE => Self::MatchReadyCancel(MatchReadyCancel::decode(&mut r)?),
            MatchFinished::OPCODE => Self::MatchFinished(MatchFinished::decode(&mut r)?),
            MatchEntered::OPCODE => Self::MatchEntered(MatchEntered::decode(&mut r)?),
            MatchExited::OPCODE => Self::MatchExited(MatchExited::decode(&mut r)?),
            MatchReadyInProgress::OPCODE => Self::MatchReadyInProgress(MatchReadyInProgress::decode(&mut r)?),
            MatchJoined::OPCODE => Self::MatchJoined(MatchJoined::decode(&mut r)?),
            MatchReadyResponse::OPCODE => Self::MatchReadyResponse(MatchReadyResponse::decode(&mut r)?),
            MatchReady::OPCODE => Self::MatchReady(MatchReady::decode(&mut r)?),
            PendingMemberUpdate::OPCODE => Self::PendingMemberUpdate(PendingMemberUpdate::decode(&mut r)?),
            LookForMatchReplacements::OPCODE => Self::LookForMatchReplacements(LookForMatchReplacements::decode(&mut r)?),
            LeaveGame::OPCODE => Self::LeaveGame(LeaveGame::decode(&mut r)?),
            MatchLeft::OPCODE => Self::MatchLeft(MatchLeft::decode(&mut r)?),
            QueueJoined::OPCODE => Self::QueueJoined(QueueJoined::decode(&mut r)?),
            QueueResult::OPCODE => Self::QueueResult(QueueResult::decode(&mut r)?),
            QueueState::OPCODE => Self::QueueState(QueueState::decode(&mut r)?),
            QueueForMatch::OPCODE => Self::QueueForMatch(QueueForMatch::decode(&mut r)?),
            RoleCheckStarted::OPCODE => Self::RoleCheckStarted(RoleCheckStarted::decode(&mut r)?),
            MatchLookingForReplacements::OPCODE => Self::MatchLookingForReplacements(MatchLookingForReplacements::decode(&mut r)?),
            QueuePartyForMatch::OPCODE => Self::QueuePartyForMatch(QueuePartyForMatch::decode(&mut r)?),
            QueueRandomMatch::OPCODE => Self::QueueRandomMatch(QueueRandomMatch::decode(&mut r)?),
            QueueRandomPartyMatch::OPCODE => Self::QueueRandomPartyMatch(QueueRandomPartyMatch::decode(&mut r)?),
            StopLookingForMatchReplacements::OPCODE => Self::StopLookingForMatchReplacements(StopLookingForMatchReplacements::decode(&mut r)?),
            MatchStoppedLookingForReplacements::OPCODE => Self::MatchStoppedLookingForReplacements(MatchStoppedLookingForReplacements::decode(&mut r)?),
            TransferIntoMatch::OPCODE => Self::TransferIntoMatch(TransferIntoMatch::decode(&mut r)?),
            MovementControlMode::OPCODE => Self::MovementControlMode(MovementControlMode::decode(&mut r)?),
            ControlAck::OPCODE => Self::ControlAck(ControlAck::decode(&mut r)?),
            SetControlledUnit::OPCODE => Self::SetControlledUnit(SetControlledUnit::decode(&mut r)?),
            ClientUnitCommands::OPCODE => Self::ClientUnitCommands(ClientUnitCommands::decode(&mut r)?),
            UnitCommands::OPCODE => Self::UnitCommands(UnitCommands::decode(&mut r)?),
            ControlRevoked::OPCODE => Self::ControlRevoked(ControlRevoked::decode(&mut r)?),
            ZoneChanged::OPCODE => Self::ZoneChanged(ZoneChanged::decode(&mut r)?),
            ClientOptionValue::OPCODE => Self::ClientOptionValue(ClientOptionValue::decode(&mut r)?),
            LoginFailure::OPCODE => Self::LoginFailure(LoginFailure::decode(&mut r)?),
            DisabledGameplaySystems::OPCODE => Self::DisabledGameplaySystems(DisabledGameplaySystems::decode(&mut r)?),
            PrerequisiteFailure::OPCODE => Self::PrerequisiteFailure(PrerequisiteFailure::decode(&mut r)?),
            ExperimentationOpen::OPCODE => Self::ExperimentationOpen(ExperimentationOpen::decode(&mut r)?),
            ScanBotState::OPCODE => Self::ScanBotState(ScanBotState::decode(&mut r)?),
            ExperimentationSolved::OPCODE => Self::ExperimentationSolved(ExperimentationSolved::decode(&mut r)?),
            SettlerBuildResult::OPCODE => Self::SettlerBuildResult(SettlerBuildResult::decode(&mut r)?),
            SettlerDepotOpen::OPCODE => Self::SettlerDepotOpen(SettlerDepotOpen::decode(&mut r)?),
            SettlerHubStatus::OPCODE => Self::SettlerHubStatus(SettlerHubStatus::decode(&mut r)?),
            SettlerHubReward::OPCODE => Self::SettlerHubReward(SettlerHubReward::decode(&mut r)?),
            SettlerBuildTier::OPCODE => Self::SettlerBuildTier(SettlerBuildTier::decode(&mut r)?),
            SettlerGroupStatus::OPCODE => Self::SettlerGroupStatus(SettlerGroupStatus::decode(&mut r)?),
            SettlerImprovementUsed::OPCODE => Self::SettlerImprovementUsed(SettlerImprovementUsed::decode(&mut r)?),
            SettlerInfrastructureComplete::OPCODE => Self::SettlerInfrastructureComplete(SettlerInfrastructureComplete::decode(&mut r)?),
            SettlerInfrastructureUpdate::OPCODE => Self::SettlerInfrastructureUpdate(SettlerInfrastructureUpdate::decode(&mut r)?),
            SettlerInfrastructureStarted::OPCODE => Self::SettlerInfrastructureStarted(SettlerInfrastructureStarted::decode(&mut r)?),
            SoldierBuildOpen::OPCODE => Self::SoldierBuildOpen(SoldierBuildOpen::decode(&mut r)?),
            SoldierOrdersText::OPCODE => Self::SoldierOrdersText(SoldierOrdersText::decode(&mut r)?),
            SoldierHoldoutUnitAdd::OPCODE => Self::SoldierHoldoutUnitAdd(SoldierHoldoutUnitAdd::decode(&mut r)?),
            SoldierHoldoutNextWave::OPCODE => Self::SoldierHoldoutNextWave(SoldierHoldoutNextWave::decode(&mut r)?),
            SoldierHoldoutUnitRemove::OPCODE => Self::SoldierHoldoutUnitRemove(SoldierHoldoutUnitRemove::decode(&mut r)?),
            SoldierHoldoutStatus::OPCODE => Self::SoldierHoldoutStatus(SoldierHoldoutStatus::decode(&mut r)?),
            SoldierHoldoutEnd::OPCODE => Self::SoldierHoldoutEnd(SoldierHoldoutEnd::decode(&mut r)?),
            SoldierBuildRequest::OPCODE => Self::SoldierBuildRequest(SoldierBuildRequest::decode(&mut r)?),
            SoldierWhackAMoleBurrows::OPCODE => Self::SoldierWhackAMoleBurrows(SoldierWhackAMoleBurrows::decode(&mut r)?),
            SoldierHoldoutDeath::OPCODE => Self::SoldierHoldoutDeath(SoldierHoldoutDeath::decode(&mut r)?),
            SoldierBuildCredits::OPCODE => Self::SoldierBuildCredits(SoldierBuildCredits::decode(&mut r)?),
            SoldierTowerBuilt::OPCODE => Self::SoldierTowerBuilt(SoldierTowerBuilt::decode(&mut r)?),
            CancelPendingWorldRemoval0687::OPCODE => Self::CancelPendingWorldRemoval0687(CancelPendingWorldRemoval0687::decode(&mut r)?),
            CancelPendingWorldRemoval0688::OPCODE => Self::CancelPendingWorldRemoval0688(CancelPendingWorldRemoval0688::decode(&mut r)?),
            PendingWorldRemovalWarning::OPCODE => Self::PendingWorldRemovalWarning(PendingWorldRemovalWarning::decode(&mut r)?),
            ActionBarUnitPetCommand::OPCODE => Self::ActionBarUnitPetCommand(ActionBarUnitPetCommand::decode(&mut r)?),
            ScanBotName::OPCODE => Self::ScanBotName(ScanBotName::decode(&mut r)?),
            PetFlairUnlocked::OPCODE => Self::PetFlairUnlocked(PetFlairUnlocked::decode(&mut r)?),
            PetSetStance::OPCODE => Self::PetSetStance(PetSetStance::decode(&mut r)?),
            PetStanceChanged::OPCODE => Self::PetStanceChanged(PetStanceChanged::decode(&mut r)?),
            PlayedTimeRequest::OPCODE => Self::PlayedTimeRequest(PlayedTimeRequest::decode(&mut r)?),
            PlayedTimeResponse::OPCODE => Self::PlayedTimeResponse(PlayedTimeResponse::decode(&mut r)?),
            PathChangeRequest::OPCODE => Self::PathChangeRequest(PathChangeRequest::decode(&mut r)?),
            PathChangeResult::OPCODE => Self::PathChangeResult(PathChangeResult::decode(&mut r)?),
            PathRefresh::OPCODE => Self::PathRefresh(PathRefresh::decode(&mut r)?),
            PathEpisodeSnapshot::OPCODE => Self::PathEpisodeSnapshot(PathEpisodeSnapshot::decode(&mut r)?),
            ScavengerClueUnitRemove::OPCODE => Self::ScavengerClueUnitRemove(ScavengerClueUnitRemove::decode(&mut r)?),
            ScavengerClueRemove::OPCODE => Self::ScavengerClueRemove(ScavengerClueRemove::decode(&mut r)?),
            ScavengerClueLocation::OPCODE => Self::ScavengerClueLocation(ScavengerClueLocation::decode(&mut r)?),
            ScavengerClueUnits::OPCODE => Self::ScavengerClueUnits(ScavengerClueUnits::decode(&mut r)?),
            PathMissionsUnlocked::OPCODE => Self::PathMissionsUnlocked(PathMissionsUnlocked::decode(&mut r)?),
            PathMissionUpdate::OPCODE => Self::PathMissionUpdate(PathMissionUpdate::decode(&mut r)?),
            PathInitialization::OPCODE => Self::PathInitialization(PathInitialization::decode(&mut r)?),
            PathUnlockRequest::OPCODE => Self::PathUnlockRequest(PathUnlockRequest::decode(&mut r)?),
            PathUnlockResult::OPCODE => Self::PathUnlockResult(PathUnlockResult::decode(&mut r)?),
            PathSetCurrentEpisode::OPCODE => Self::PathSetCurrentEpisode(PathSetCurrentEpisode::decode(&mut r)?),
            PTRCharacterCopy::OPCODE => Self::PTRCharacterCopy(PTRCharacterCopy::decode(&mut r)?),
            PTRCharacterCopyQueued::OPCODE => Self::PTRCharacterCopyQueued(PTRCharacterCopyQueued::decode(&mut r)?),
            PublicEventCastVote::OPCODE => Self::PublicEventCastVote(PublicEventCastVote::decode(&mut r)?),
            PublicEventVoteStart::OPCODE => Self::PublicEventVoteStart(PublicEventVoteStart::decode(&mut r)?),
            PublicEventVoteEnd::OPCODE => Self::PublicEventVoteEnd(PublicEventVoteEnd::decode(&mut r)?),
            PublicEventVoteSync::OPCODE => Self::PublicEventVoteSync(PublicEventVoteSync::decode(&mut r)?),
            PublicEventVoteTallied::OPCODE => Self::PublicEventVoteTallied(PublicEventVoteTallied::decode(&mut r)?),
            QueueFinished::OPCODE => Self::QueueFinished(QueueFinished::decode(&mut r)?),
            QueueStatus::OPCODE => Self::QueueStatus(QueueStatus::decode(&mut r)?),
            RandomRollRequest::OPCODE => Self::RandomRollRequest(RandomRollRequest::decode(&mut r)?),
            RandomRollResult::OPCODE => Self::RandomRollResult(RandomRollResult::decode(&mut r)?),
            CinematicCameraVectorReport::OPCODE => Self::CinematicCameraVectorReport(CinematicCameraVectorReport::decode(&mut r)?),
            CinematicCameraSplineReport::OPCODE => Self::CinematicCameraSplineReport(CinematicCameraSplineReport::decode(&mut r)?),
            CinematicCameraUnitReport::OPCODE => Self::CinematicCameraUnitReport(CinematicCameraUnitReport::decode(&mut r)?),
            CinematicState::OPCODE => Self::CinematicState(CinematicState::decode(&mut r)?),
            CinematicWhiteOutFinished::OPCODE => Self::CinematicWhiteOutFinished(CinematicWhiteOutFinished::decode(&mut r)?),
            LocalizedFloater::OPCODE => Self::LocalizedFloater(LocalizedFloater::decode(&mut r)?),
            CommunicatorText::OPCODE => Self::CommunicatorText(CommunicatorText::decode(&mut r)?),
            UnitSay::OPCODE => Self::UnitSay(UnitSay::decode(&mut r)?),
            UnitDialogBlocked::OPCODE => Self::UnitDialogBlocked(UnitDialogBlocked::decode(&mut r)?),
            CommunicatorMessage::OPCODE => Self::CommunicatorMessage(CommunicatorMessage::decode(&mut r)?),
            StoryPanelById::OPCODE => Self::StoryPanelById(StoryPanelById::decode(&mut r)?),
            StoryPanelText::OPCODE => Self::StoryPanelText(StoryPanelText::decode(&mut r)?),
            UnitYell::OPCODE => Self::UnitYell(UnitYell::decode(&mut r)?),
            RealmList::OPCODE => Self::RealmList(RealmList::decode(&mut r)?),
            RealmTransferResult::OPCODE => Self::RealmTransferResult(RealmTransferResult::decode(&mut r)?),
            PetDespawned::OPCODE => Self::PetDespawned(PetDespawned::decode(&mut r)?),
            CharacterRename::OPCODE => Self::CharacterRename(CharacterRename::decode(&mut r)?),
            SetCharacterTitle::OPCODE => Self::SetCharacterTitle(SetCharacterTitle::decode(&mut r)?),
            ClaimDailyLoginRewards::OPCODE => Self::ClaimDailyLoginRewards(ClaimDailyLoginRewards::decode(&mut r)?),
            OpenFortunesWorldNotify::OPCODE => Self::OpenFortunesWorldNotify(OpenFortunesWorldNotify::decode(&mut r)?),
            ClaimPremiumLockboxKey::OPCODE => Self::ClaimPremiumLockboxKey(ClaimPremiumLockboxKey::decode(&mut r)?),
            RealmJoinRedirect::OPCODE => Self::RealmJoinRedirect(RealmJoinRedirect::decode(&mut r)?),
            RealmListRefreshRequest::OPCODE => Self::RealmListRefreshRequest(RealmListRefreshRequest::decode(&mut r)?),
            ResetInstancesSlashRequest::OPCODE => Self::ResetInstancesSlashRequest(ResetInstancesSlashRequest::decode(&mut r)?),
            RewardTrackEntryUpdate::OPCODE => Self::RewardTrackEntryUpdate(RewardTrackEntryUpdate::decode(&mut r)?),
            ClaimRewardTrackPoint::OPCODE => Self::ClaimRewardTrackPoint(ClaimRewardTrackPoint::decode(&mut r)?),
            ChooseActiveRewardTrack::OPCODE => Self::ChooseActiveRewardTrack(ChooseActiveRewardTrack::decode(&mut r)?),
            RewardTracksSnapshot::OPCODE => Self::RewardTracksSnapshot(RewardTracksSnapshot::decode(&mut r)?),
            RewardTrackProgressUpdate::OPCODE => Self::RewardTrackProgressUpdate(RewardTrackProgressUpdate::decode(&mut r)?),
            CharacterSelect::OPCODE => Self::CharacterSelect(CharacterSelect::decode(&mut r)?),
            SelectRealm::OPCODE => Self::SelectRealm(SelectRealm::decode(&mut r)?),
            CharacterListRequest::OPCODE => Self::CharacterListRequest(CharacterListRequest::decode(&mut r)?),
            SetInteraction::OPCODE => Self::SetInteraction(SetInteraction::decode(&mut r)?),
            PetSetFlairInSlot::OPCODE => Self::PetSetFlairInSlot(PetSetFlairInSlot::decode(&mut r)?),
            LootList::OPCODE => Self::LootList(LootList::decode(&mut r)?),
            SpellGo::OPCODE => Self::SpellGo(SpellGo::decode(&mut r)?),
            SpellEffectRemoved::OPCODE => Self::SpellEffectRemoved(SpellEffectRemoved::decode(&mut r)?),
            SpellReflectedDamage::OPCODE => Self::SpellReflectedDamage(SpellReflectedDamage::decode(&mut r)?),
            PlayerEffectRemoved::OPCODE => Self::PlayerEffectRemoved(PlayerEffectRemoved::decode(&mut r)?),
            SpellEffectDamageList::OPCODE => Self::SpellEffectDamageList(SpellEffectDamageList::decode(&mut r)?),
            SpellFinishWithReason::OPCODE => Self::SpellFinishWithReason(SpellFinishWithReason::decode(&mut r)?),
            SpellFailed::OPCODE => Self::SpellFailed(SpellFailed::decode(&mut r)?),
            SpellTargetResults::OPCODE => Self::SpellTargetResults(SpellTargetResults::decode(&mut r)?),
            SpellCastResult::OPCODE => Self::SpellCastResult(SpellCastResult::decode(&mut r)?),
            SpellStartOwn::OPCODE => Self::SpellStartOwn(SpellStartOwn::decode(&mut r)?),
            SpellFinish::OPCODE => Self::SpellFinish(SpellFinish::decode(&mut r)?),
            SpellStart::OPCODE => Self::SpellStart(SpellStart::decode(&mut r)?),
            CancelCast::OPCODE => Self::CancelCast(CancelCast::decode(&mut r)?),
            CancelBuff::OPCODE => Self::CancelBuff(CancelBuff::decode(&mut r)?),
            SpellCooldown::OPCODE => Self::SpellCooldown(SpellCooldown::decode(&mut r)?),
            SpellCooldownsCleared::OPCODE => Self::SpellCooldownsCleared(SpellCooldownsCleared::decode(&mut r)?),
            SpellTargetDurationReset::OPCODE => Self::SpellTargetDurationReset(SpellTargetDurationReset::decode(&mut r)?),
            SpellTargetStacks::OPCODE => Self::SpellTargetStacks(SpellTargetStacks::decode(&mut r)?),
            SpellTargetsRemoved::OPCODE => Self::SpellTargetsRemoved(SpellTargetsRemoved::decode(&mut r)?),
            SpellEffectDuration::OPCODE => Self::SpellEffectDuration(SpellEffectDuration::decode(&mut r)?),
            SpellTargetStackRemoved::OPCODE => Self::SpellTargetStackRemoved(SpellTargetStackRemoved::decode(&mut r)?),
            SpellThresholdClear::OPCODE => Self::SpellThresholdClear(SpellThresholdClear::decode(&mut r)?),
            SpellThresholdCancel::OPCODE => Self::SpellThresholdCancel(SpellThresholdCancel::decode(&mut r)?),
            SpellThresholdStart::OPCODE => Self::SpellThresholdStart(SpellThresholdStart::decode(&mut r)?),
            SpellThresholdUpdate::OPCODE => Self::SpellThresholdUpdate(SpellThresholdUpdate::decode(&mut r)?),
            SpellTargetAdded::OPCODE => Self::SpellTargetAdded(SpellTargetAdded::decode(&mut r)?),
            SpellTargetEffectsExpired::OPCODE => Self::SpellTargetEffectsExpired(SpellTargetEffectsExpired::decode(&mut r)?),
            StorefrontGiftOffer::OPCODE => Self::StorefrontGiftOffer(StorefrontGiftOffer::decode(&mut r)?),
            StorefrontPurchaseOffer::OPCODE => Self::StorefrontPurchaseOffer(StorefrontPurchaseOffer::decode(&mut r)?),
            StorefrontCatalogRequest::OPCODE => Self::StorefrontCatalogRequest(StorefrontCatalogRequest::decode(&mut r)?),
            StorefrontHistoryRequest::OPCODE => Self::StorefrontHistoryRequest(StorefrontHistoryRequest::decode(&mut r)?),
            ReportBug::OPCODE => Self::ReportBug(ReportBug::decode(&mut r)?),
            SupportStuck::OPCODE => Self::SupportStuck(SupportStuck::decode(&mut r)?),
            TakeAccountItem::OPCODE => Self::TakeAccountItem(TakeAccountItem::decode(&mut r)?),
            TaxiLanding::OPCODE => Self::TaxiLanding(TaxiLanding::decode(&mut r)?),
            ServerTimeOfDay::OPCODE => Self::ServerTimeOfDay(ServerTimeOfDay::decode(&mut r)?),
            CraftingAdditive::OPCODE => Self::CraftingAdditive(CraftingAdditive::decode(&mut r)?),
            ProfessionModifiers::OPCODE => Self::ProfessionModifiers(ProfessionModifiers::decode(&mut r)?),
            CraftingAbandon::OPCODE => Self::CraftingAbandon(CraftingAbandon::decode(&mut r)?),
            TradeskillPickTalent::OPCODE => Self::TradeskillPickTalent(TradeskillPickTalent::decode(&mut r)?),
            CraftingCompleteCircuit::OPCODE => Self::CraftingCompleteCircuit(CraftingCompleteCircuit::decode(&mut r)?),
            CraftingComplete::OPCODE => Self::CraftingComplete(CraftingComplete::decode(&mut r)?),
            CraftingCraftItemCatalyst::OPCODE => Self::CraftingCraftItemCatalyst(CraftingCraftItemCatalyst::decode(&mut r)?),
            CraftingCraftItem::OPCODE => Self::CraftingCraftItem(CraftingCraftItem::decode(&mut r)?),
            CraftingFinish::OPCODE => Self::CraftingFinish(CraftingFinish::decode(&mut r)?),
            CraftingCurrentCraft::OPCODE => Self::CraftingCurrentCraft(CraftingCurrentCraft::decode(&mut r)?),
            ProfessionsLoad::OPCODE => Self::ProfessionsLoad(ProfessionsLoad::decode(&mut r)?),
            TradeskillLearn::OPCODE => Self::TradeskillLearn(TradeskillLearn::decode(&mut r)?),
            TradeskillResetTalents::OPCODE => Self::TradeskillResetTalents(TradeskillResetTalents::decode(&mut r)?),
            RuneSlotAdd::OPCODE => Self::RuneSlotAdd(RuneSlotAdd::decode(&mut r)?),
            RuneSlotClear::OPCODE => Self::RuneSlotClear(RuneSlotClear::decode(&mut r)?),
            RuneInstall::OPCODE => Self::RuneInstall(RuneInstall::decode(&mut r)?),
            RuneSlotReroll::OPCODE => Self::RuneSlotReroll(RuneSlotReroll::decode(&mut r)?),
            TradeskillSigilResult::OPCODE => Self::TradeskillSigilResult(TradeskillSigilResult::decode(&mut r)?),
            SchematicRemoveLearned::OPCODE => Self::SchematicRemoveLearned(SchematicRemoveLearned::decode(&mut r)?),
            SchematicAddLearned::OPCODE => Self::SchematicAddLearned(SchematicAddLearned::decode(&mut r)?),
            ProfessionUpdate::OPCODE => Self::ProfessionUpdate(ProfessionUpdate::decode(&mut r)?),
            TradeskillRelearnCooldown::OPCODE => Self::TradeskillRelearnCooldown(TradeskillRelearnCooldown::decode(&mut r)?),
            RealmTransferDestinations::OPCODE => Self::RealmTransferDestinations(RealmTransferDestinations::decode(&mut r)?),
            VehiclePassengerAdded::OPCODE => Self::VehiclePassengerAdded(VehiclePassengerAdded::decode(&mut r)?),
            PlayUnitVoiceSound::OPCODE => Self::PlayUnitVoiceSound(PlayUnitVoiceSound::decode(&mut r)?),
            UnitAware::OPCODE => Self::UnitAware(UnitAware::decode(&mut r)?),
            UnitCCStateSet::OPCODE => Self::UnitCCStateSet(UnitCCStateSet::decode(&mut r)?),
            UnitCCStateRemove::OPCODE => Self::UnitCCStateRemove(UnitCCStateRemove::decode(&mut r)?),
            UnitDisplayFlags::OPCODE => Self::UnitDisplayFlags(UnitDisplayFlags::decode(&mut r)?),
            UnitDeathState::OPCODE => Self::UnitDeathState(UnitDeathState::decode(&mut r)?),
            DuelAccepted::OPCODE => Self::DuelAccepted(DuelAccepted::decode(&mut r)?),
            DuelFinished::OPCODE => Self::DuelFinished(DuelFinished::decode(&mut r)?),
            DuelBegin::OPCODE => Self::DuelBegin(DuelBegin::decode(&mut r)?),
            DuelRequest::OPCODE => Self::DuelRequest(DuelRequest::decode(&mut r)?),
            UnitEvaded::OPCODE => Self::UnitEvaded(UnitEvaded::decode(&mut r)?),
            UnitCombatState::OPCODE => Self::UnitCombatState(UnitCombatState::decode(&mut r)?),
            UnitMountLink::OPCODE => Self::UnitMountLink(UnitMountLink::decode(&mut r)?),
            LootOwnerCleared::OPCODE => Self::LootOwnerCleared(LootOwnerCleared::decode(&mut r)?),
            LootRollChoiceNotice::OPCODE => Self::LootRollChoiceNotice(LootRollChoiceNotice::decode(&mut r)?),
            LootRollResult::OPCODE => Self::LootRollResult(LootRollResult::decode(&mut r)?),
            UnitDestroyedByEvent::OPCODE => Self::UnitDestroyedByEvent(UnitDestroyedByEvent::decode(&mut r)?),
            LootItemNotice::OPCODE => Self::LootItemNotice(LootItemNotice::decode(&mut r)?),
            UnitScanCreatureInfo::OPCODE => Self::UnitScanCreatureInfo(UnitScanCreatureInfo::decode(&mut r)?),
            UnitScanState::OPCODE => Self::UnitScanState(UnitScanState::decode(&mut r)?),
            UnitScanSpecimenSurvey::OPCODE => Self::UnitScanSpecimenSurvey(UnitScanSpecimenSurvey::decode(&mut r)?),
            UnitScanFieldStudy::OPCODE => Self::UnitScanFieldStudy(UnitScanFieldStudy::decode(&mut r)?),
            UnitSettlerImprovementInfo::OPCODE => Self::UnitSettlerImprovementInfo(UnitSettlerImprovementInfo::decode(&mut r)?),
            SettlerHubValues::OPCODE => Self::SettlerHubValues(SettlerHubValues::decode(&mut r)?),
            UnitPath::OPCODE => Self::UnitPath(UnitPath::decode(&mut r)?),
            VehiclePassengerRemoved::OPCODE => Self::VehiclePassengerRemoved(VehiclePassengerRemoved::decode(&mut r)?),
            UnitIndexedValue::OPCODE => Self::UnitIndexedValue(UnitIndexedValue::decode(&mut r)?),
            UnitStealth::OPCODE => Self::UnitStealth(UnitStealth::decode(&mut r)?),
            UnitUnaware::OPCODE => Self::UnitUnaware(UnitUnaware::decode(&mut r)?),
            UnitModelUpdate::OPCODE => Self::UnitModelUpdate(UnitModelUpdate::decode(&mut r)?),
            UnitTargetThreat::OPCODE => Self::UnitTargetThreat(UnitTargetThreat::decode(&mut r)?),
            TargetThreatList::OPCODE => Self::TargetThreatList(TargetThreatList::decode(&mut r)?),
            UnitThreatEntry::OPCODE => Self::UnitThreatEntry(UnitThreatEntry::decode(&mut r)?),
            VendorItems::OPCODE => Self::VendorItems(VendorItems::decode(&mut r)?),
            CostumeUnlockItemFromInventory::OPCODE => Self::CostumeUnlockItemFromInventory(CostumeUnlockItemFromInventory::decode(&mut r)?),
            AbilityCharges::OPCODE => Self::AbilityCharges(AbilityCharges::decode(&mut r)?),
            PlayerCounterUpdate::OPCODE => Self::PlayerCounterUpdate(PlayerCounterUpdate::decode(&mut r)?),
            RewardProperties::OPCODE => Self::RewardProperties(RewardProperties::decode(&mut r)?),
            PlayerHealth::OPCODE => Self::PlayerHealth(PlayerHealth::decode(&mut r)?),
            UnitItemVisuals::OPCODE => Self::UnitItemVisuals(UnitItemVisuals::decode(&mut r)?),
            UnitAffiliationUpdate::OPCODE => Self::UnitAffiliationUpdate(UnitAffiliationUpdate::decode(&mut r)?),
            UnitStatFloat::OPCODE => Self::UnitStatFloat(UnitStatFloat::decode(&mut r)?),
            UnitHealth::OPCODE => Self::UnitHealth(UnitHealth::decode(&mut r)?),
            UnitStatInteger::OPCODE => Self::UnitStatInteger(UnitStatInteger::decode(&mut r)?),
            UnitProperties::OPCODE => Self::UnitProperties(UnitProperties::decode(&mut r)?),
            UnitPostureStateUpdate::OPCODE => Self::UnitPostureStateUpdate(UnitPostureStateUpdate::decode(&mut r)?),
            UnitStatMax::OPCODE => Self::UnitStatMax(UnitStatMax::decode(&mut r)?),
            ItemUseRequest::OPCODE => Self::ItemUseRequest(ItemUseRequest::decode(&mut r)?),
            AccountCurrencyList::OPCODE => Self::AccountCurrencyList(AccountCurrencyList::decode(&mut r)?),
            AccountCurrencyUpdate::OPCODE => Self::AccountCurrencyUpdate(AccountCurrencyUpdate::decode(&mut r)?),
            AccountItemList::OPCODE => Self::AccountItemList(AccountItemList::decode(&mut r)?),
            DailyLoginRewardState::OPCODE => Self::DailyLoginRewardState(DailyLoginRewardState::decode(&mut r)?),
            AccountOperationResults::OPCODE => Self::AccountOperationResults(AccountOperationResults::decode(&mut r)?),
            AccountEntitlementUpdate::OPCODE => Self::AccountEntitlementUpdate(AccountEntitlementUpdate::decode(&mut r)?),
            AccountItemAdd::OPCODE => Self::AccountItemAdd(AccountItemAdd::decode(&mut r)?),
            AccountPendingItemAdd::OPCODE => Self::AccountPendingItemAdd(AccountPendingItemAdd::decode(&mut r)?),
            AccountPendingItemsClear::OPCODE => Self::AccountPendingItemsClear(AccountPendingItemsClear::decode(&mut r)?),
            AccountPendingItemsList::OPCODE => Self::AccountPendingItemsList(AccountPendingItemsList::decode(&mut r)?),
            AccountItemRemove::OPCODE => Self::AccountItemRemove(AccountItemRemove::decode(&mut r)?),
            AccountPendingItemGroupRemove::OPCODE => Self::AccountPendingItemGroupRemove(AccountPendingItemGroupRemove::decode(&mut r)?),
            AccountTier::OPCODE => Self::AccountTier(AccountTier::decode(&mut r)?),
            StoreCatalogReady::OPCODE => Self::StoreCatalogReady(StoreCatalogReady::decode(&mut r)?),
            StoreCatalogHeader::OPCODE => Self::StoreCatalogHeader(StoreCatalogHeader::decode(&mut r)?),
            StoreCatalogUpdated::OPCODE => Self::StoreCatalogUpdated(StoreCatalogUpdated::decode(&mut r)?),
            StoreCatalogOffers::OPCODE => Self::StoreCatalogOffers(StoreCatalogOffers::decode(&mut r)?),
            StorePurchaseOfferResult::OPCODE => Self::StorePurchaseOfferResult(StorePurchaseOfferResult::decode(&mut r)?),
            StoreGiftOfferResult::OPCODE => Self::StoreGiftOfferResult(StoreGiftOfferResult::decode(&mut r)?),
            StorePurchaseHistory::OPCODE => Self::StorePurchaseHistory(StorePurchaseHistory::decode(&mut r)?),
            MovementSendIntervalUpdate::OPCODE => Self::MovementSendIntervalUpdate(MovementSendIntervalUpdate::decode(&mut r)?),
            CancelCommodityOrder::OPCODE => Self::CancelCommodityOrder(CancelCommodityOrder::decode(&mut r)?),
            CancelItemAuction::OPCODE => Self::CancelItemAuction(CancelItemAuction::decode(&mut r)?),
            ChallengeSharedPrompt::OPCODE => Self::ChallengeSharedPrompt(ChallengeSharedPrompt::decode(&mut r)?),
            ChallengeShareTimedOut::OPCODE => Self::ChallengeShareTimedOut(ChallengeShareTimedOut::decode(&mut r)?),
            LootMasterAssign::OPCODE => Self::LootMasterAssign(LootMasterAssign::decode(&mut r)?),
            ItemCharges::OPCODE => Self::ItemCharges(ItemCharges::decode(&mut r)?),
            HideInstanceGameModeDialog::OPCODE => Self::HideInstanceGameModeDialog(HideInstanceGameModeDialog::decode(&mut r)?),
            ElderPointsLimitReached::OPCODE => Self::ElderPointsLimitReached(ElderPointsLimitReached::decode(&mut r)?),
            CountdownTimer::OPCODE => Self::CountdownTimer(CountdownTimer::decode(&mut r)?),
            GalacticArchiveReset::OPCODE => Self::GalacticArchiveReset(GalacticArchiveReset::decode(&mut r)?),
            GalacticArchiveUnlockRequest::OPCODE => Self::GalacticArchiveUnlockRequest(GalacticArchiveUnlockRequest::decode(&mut r)?),
            GalacticArchiveArticleUpdate::OPCODE => Self::GalacticArchiveArticleUpdate(GalacticArchiveArticleUpdate::decode(&mut r)?),
            GalacticArchiveSetViewed::OPCODE => Self::GalacticArchiveSetViewed(GalacticArchiveSetViewed::decode(&mut r)?),
            ShowGuildHolomark::OPCODE => Self::ShowGuildHolomark(ShowGuildHolomark::decode(&mut r)?),
            SetPlayerPreferenceOption::OPCODE => Self::SetPlayerPreferenceOption(SetPlayerPreferenceOption::decode(&mut r)?),
            QuestObjectiveLocationUpdate::OPCODE => Self::QuestObjectiveLocationUpdate(QuestObjectiveLocationUpdate::decode(&mut r)?),
            PublicEventLiveStatsUpdate::OPCODE => Self::PublicEventLiveStatsUpdate(PublicEventLiveStatsUpdate::decode(&mut r)?),
            PublicEventLocationUpdate::OPCODE => Self::PublicEventLocationUpdate(PublicEventLocationUpdate::decode(&mut r)?),
            PublicEventObjectiveSecondaryUpdate::OPCODE => Self::PublicEventObjectiveSecondaryUpdate(PublicEventObjectiveSecondaryUpdate::decode(&mut r)?),
            PublicEventObjectiveRegionUpdate::OPCODE => Self::PublicEventObjectiveRegionUpdate(PublicEventObjectiveRegionUpdate::decode(&mut r)?),
            PublicEventTeamChange::OPCODE => Self::PublicEventTeamChange(PublicEventTeamChange::decode(&mut r)?),
            PveRatingUpdate::OPCODE => Self::PveRatingUpdate(PveRatingUpdate::decode(&mut r)?),
            PvpFlagCooldownClear::OPCODE => Self::PvpFlagCooldownClear(PvpFlagCooldownClear::decode(&mut r)?),
            PvpFlagCooldownSet::OPCODE => Self::PvpFlagCooldownSet(PvpFlagCooldownSet::decode(&mut r)?),
            PvpRatingSnapshot::OPCODE => Self::PvpRatingSnapshot(PvpRatingSnapshot::decode(&mut r)?),
            RapidTransportRequest::OPCODE => Self::RapidTransportRequest(RapidTransportRequest::decode(&mut r)?),
            CommitCharacterCustomization::OPCODE => Self::CommitCharacterCustomization(CommitCharacterCustomization::decode(&mut r)?),
            RepairItemCompleted::OPCODE => Self::RepairItemCompleted(RepairItemCompleted::decode(&mut r)?),
            ResetSingleInstance::OPCODE => Self::ResetSingleInstance(ResetSingleInstance::decode(&mut r)?),
            ShowInstanceRestrictedDialog::OPCODE => Self::ShowInstanceRestrictedDialog(ShowInstanceRestrictedDialog::decode(&mut r)?),
            SetClassInnateAbilityIndex::OPCODE => Self::SetClassInnateAbilityIndex(SetClassInnateAbilityIndex::decode(&mut r)?),
            PlayerPhaseMasks::OPCODE => Self::PlayerPhaseMasks(PlayerPhaseMasks::decode(&mut r)?),
            QuestWorldStateUpdate::OPCODE => Self::QuestWorldStateUpdate(QuestWorldStateUpdate::decode(&mut r)?),
            TogglePvpFlags::OPCODE => Self::TogglePvpFlags(TogglePvpFlags::decode(&mut r)?),
            PlayAlertSound::OPCODE => Self::PlayAlertSound(PlayAlertSound::decode(&mut r)?),
            ActivateToggledSpell::OPCODE => Self::ActivateToggledSpell(ActivateToggledSpell::decode(&mut r)?),
            Sprint::OPCODE => Self::Sprint(Sprint::decode(&mut r)?),
            UnitTaggedByMe::OPCODE => Self::UnitTaggedByMe(UnitTaggedByMe::decode(&mut r)?),
            ElderPointsGained::OPCODE => Self::ElderPointsGained(ElderPointsGained::decode(&mut r)?),
            VanityPetUnlocked::OPCODE => Self::VanityPetUnlocked(VanityPetUnlocked::decode(&mut r)?),
            PlayerPrimeLevels::OPCODE => Self::PlayerPrimeLevels(PlayerPrimeLevels::decode(&mut r)?),
            ChatChannelJoinRequest::OPCODE => Self::ChatChannelJoinRequest(ChatChannelJoinRequest::decode(&mut r)?),
            ChatChannelKick::OPCODE => Self::ChatChannelKick(ChatChannelKick::decode(&mut r)?),
            ChatChannelLeave::OPCODE => Self::ChatChannelLeave(ChatChannelLeave::decode(&mut r)?),
            ChatChannelSetModerator::OPCODE => Self::ChatChannelSetModerator(ChatChannelSetModerator::decode(&mut r)?),
            ChatChannelSetMute::OPCODE => Self::ChatChannelSetMute(ChatChannelSetMute::decode(&mut r)?),
            ChatChannelPassOwner::OPCODE => Self::ChatChannelPassOwner(ChatChannelPassOwner::decode(&mut r)?),
            ChatChannelSetPassword::OPCODE => Self::ChatChannelSetPassword(ChatChannelSetPassword::decode(&mut r)?),
            ChatChannelRequestMembers::OPCODE => Self::ChatChannelRequestMembers(ChatChannelRequestMembers::decode(&mut r)?),
            PetFlairCleared::OPCODE => Self::PetFlairCleared(PetFlairCleared::decode(&mut r)?),
            ClientEventTelemetry::OPCODE => Self::ClientEventTelemetry(ClientEventTelemetry::decode(&mut r)?),
            ClientDiagnosticReport::OPCODE => Self::ClientDiagnosticReport(ClientDiagnosticReport::decode(&mut r)?),
            ClientRenderProfilerStats::OPCODE => Self::ClientRenderProfilerStats(ClientRenderProfilerStats::decode(&mut r)?),
            NetworkBandwidthStats::OPCODE => Self::NetworkBandwidthStats(NetworkBandwidthStats::decode(&mut r)?),
            ClientFramePerformanceStats::OPCODE => Self::ClientFramePerformanceStats(ClientFramePerformanceStats::decode(&mut r)?),
            SetClientOptionFlags::OPCODE => Self::SetClientOptionFlags(SetClientOptionFlags::decode(&mut r)?),
            SetCombatLogDisableFlags::OPCODE => Self::SetCombatLogDisableFlags(SetCombatLogDisableFlags::decode(&mut r)?),
            CommodityOrderFilledPartial::OPCODE => Self::CommodityOrderFilledPartial(CommodityOrderFilledPartial::decode(&mut r)?),
            CommodityOrderRemoved::OPCODE => Self::CommodityOrderRemoved(CommodityOrderRemoved::decode(&mut r)?),
            CommodityInfoResults::OPCODE => Self::CommodityInfoResults(CommodityInfoResults::decode(&mut r)?),
            CommunityRenameResult::OPCODE => Self::CommunityRenameResult(CommunityRenameResult::decode(&mut r)?),
            ContractGoodQualityChanged::OPCODE => Self::ContractGoodQualityChanged(ContractGoodQualityChanged::decode(&mut r)?),
            CostumeItemUnlockBatchResult::OPCODE => Self::CostumeItemUnlockBatchResult(CostumeItemUnlockBatchResult::decode(&mut r)?),
            UnitVisualEffects::OPCODE => Self::UnitVisualEffects(UnitVisualEffects::decode(&mut r)?),
            UnitVisualEffect::OPCODE => Self::UnitVisualEffect(UnitVisualEffect::decode(&mut r)?),
            UnitVisualGroup::OPCODE => Self::UnitVisualGroup(UnitVisualGroup::decode(&mut r)?),
            CancelCREDDOrder::OPCODE => Self::CancelCREDDOrder(CancelCREDDOrder::decode(&mut r)?),
            RequestCREDDExchangeInfo::OPCODE => Self::RequestCREDDExchangeInfo(RequestCREDDExchangeInfo::decode(&mut r)?),
            CustomerSurveyRequest::OPCODE => Self::CustomerSurveyRequest(CustomerSurveyRequest::decode(&mut r)?),
            CustomerSurveySendResult::OPCODE => Self::CustomerSurveySendResult(CustomerSurveySendResult::decode(&mut r)?),
            FriendshipAccountAddByEmail::OPCODE => Self::FriendshipAccountAddByEmail(FriendshipAccountAddByEmail::decode(&mut r)?),
            FriendshipAccountAddByUpgrade::OPCODE => Self::FriendshipAccountAddByUpgrade(FriendshipAccountAddByUpgrade::decode(&mut r)?),
            FriendshipAccountCharacterOnlineUpdate::OPCODE => Self::FriendshipAccountCharacterOnlineUpdate(FriendshipAccountCharacterOnlineUpdate::decode(&mut r)?),
            FriendshipAccountCharacterOffline::OPCODE => Self::FriendshipAccountCharacterOffline(FriendshipAccountCharacterOffline::decode(&mut r)?),
            FriendshipSetPublicDisplayName::OPCODE => Self::FriendshipSetPublicDisplayName(FriendshipSetPublicDisplayName::decode(&mut r)?),
            FriendshipAccountDisplayNameUpdate::OPCODE => Self::FriendshipAccountDisplayNameUpdate(FriendshipAccountDisplayNameUpdate::decode(&mut r)?),
            FriendshipAccountSetPrivateData::OPCODE => Self::FriendshipAccountSetPrivateData(FriendshipAccountSetPrivateData::decode(&mut r)?),
            FriendshipSetIgnoreStrangerInvites::OPCODE => Self::FriendshipSetIgnoreStrangerInvites(FriendshipSetIgnoreStrangerInvites::decode(&mut r)?),
            FriendshipAccountInvitesSnapshot::OPCODE => Self::FriendshipAccountInvitesSnapshot(FriendshipAccountInvitesSnapshot::decode(&mut r)?),
            FriendshipAccountInviteRemoved::OPCODE => Self::FriendshipAccountInviteRemoved(FriendshipAccountInviteRemoved::decode(&mut r)?),
            FriendshipAccountInviteRespond::OPCODE => Self::FriendshipAccountInviteRespond(FriendshipAccountInviteRespond::decode(&mut r)?),
            FriendshipAccountInviteMarkSeen::OPCODE => Self::FriendshipAccountInviteMarkSeen(FriendshipAccountInviteMarkSeen::decode(&mut r)?),
            FriendshipAccountFriendsSnapshot::OPCODE => Self::FriendshipAccountFriendsSnapshot(FriendshipAccountFriendsSnapshot::decode(&mut r)?),
            FriendshipAccountLocationUpdate::OPCODE => Self::FriendshipAccountLocationUpdate(FriendshipAccountLocationUpdate::decode(&mut r)?),
            FriendshipAccountPersonalFlagsUpdate::OPCODE => Self::FriendshipAccountPersonalFlagsUpdate(FriendshipAccountPersonalFlagsUpdate::decode(&mut r)?),
            FriendshipAccountPersonalStatusSnapshot::OPCODE => Self::FriendshipAccountPersonalStatusSnapshot(FriendshipAccountPersonalStatusSnapshot::decode(&mut r)?),
            FriendshipSetAccountPresenceState::OPCODE => Self::FriendshipSetAccountPresenceState(FriendshipSetAccountPresenceState::decode(&mut r)?),
            FriendshipAccountPresenceUpdate::OPCODE => Self::FriendshipAccountPresenceUpdate(FriendshipAccountPresenceUpdate::decode(&mut r)?),
            FriendshipSetPublicNote::OPCODE => Self::FriendshipSetPublicNote(FriendshipSetPublicNote::decode(&mut r)?),
            FriendshipAccountPublicNoteUpdate::OPCODE => Self::FriendshipAccountPublicNoteUpdate(FriendshipAccountPublicNoteUpdate::decode(&mut r)?),
            FriendshipAccountPrivateNoteUpdate::OPCODE => Self::FriendshipAccountPrivateNoteUpdate(FriendshipAccountPrivateNoteUpdate::decode(&mut r)?),
            FriendshipAccountRemove::OPCODE => Self::FriendshipAccountRemove(FriendshipAccountRemove::decode(&mut r)?),
            FriendshipAccountRemoved::OPCODE => Self::FriendshipAccountRemoved(FriendshipAccountRemoved::decode(&mut r)?),
            FriendshipAccountLastOnlineUpdate::OPCODE => Self::FriendshipAccountLastOnlineUpdate(FriendshipAccountLastOnlineUpdate::decode(&mut r)?),
            FriendshipAccountCharacterLevelUpdate::OPCODE => Self::FriendshipAccountCharacterLevelUpdate(FriendshipAccountCharacterLevelUpdate::decode(&mut r)?),
            FriendshipSetAutoResponseMessages::OPCODE => Self::FriendshipSetAutoResponseMessages(FriendshipSetAutoResponseMessages::decode(&mut r)?),
            FriendshipGetLocationsRequest::OPCODE => Self::FriendshipGetLocationsRequest(FriendshipGetLocationsRequest::decode(&mut r)?),
            FriendshipLocationsResponse::OPCODE => Self::FriendshipLocationsResponse(FriendshipLocationsResponse::decode(&mut r)?),
            FriendshipCharacterLevelUpdate::OPCODE => Self::FriendshipCharacterLevelUpdate(FriendshipCharacterLevelUpdate::decode(&mut r)?),
            FriendshipSetNoteByIdentity::OPCODE => Self::FriendshipSetNoteByIdentity(FriendshipSetNoteByIdentity::decode(&mut r)?),
            FriendshipSetNoteByName::OPCODE => Self::FriendshipSetNoteByName(FriendshipSetNoteByName::decode(&mut r)?),
            FriendshipNoteUpdated::OPCODE => Self::FriendshipNoteUpdated(FriendshipNoteUpdated::decode(&mut r)?),
            FriendshipTypeUpdated::OPCODE => Self::FriendshipTypeUpdated(FriendshipTypeUpdated::decode(&mut r)?),
            ServerConsoleCommand::OPCODE => Self::ServerConsoleCommand(ServerConsoleCommand::decode(&mut r)?),
            RequestCommodityInfo::OPCODE => Self::RequestCommodityInfo(RequestCommodityInfo::decode(&mut r)?),
            RequestCREDDHistory::OPCODE => Self::RequestCREDDHistory(RequestCREDDHistory::decode(&mut r)?),
            RequestOwnedCommodityOrders::OPCODE => Self::RequestOwnedCommodityOrders(RequestOwnedCommodityOrders::decode(&mut r)?),
            RequestOwnedItemAuctions::OPCODE => Self::RequestOwnedItemAuctions(RequestOwnedItemAuctions::decode(&mut r)?),
            GiftPendingItemGroupToAccount::OPCODE => Self::GiftPendingItemGroupToAccount(GiftPendingItemGroupToAccount::decode(&mut r)?),
            GiftPendingItemGroupToCharacter::OPCODE => Self::GiftPendingItemGroupToCharacter(GiftPendingItemGroupToCharacter::decode(&mut r)?),
            ConfirmPartialUnlockRequest::OPCODE => Self::ConfirmPartialUnlockRequest(ConfirmPartialUnlockRequest::decode(&mut r)?),
            GroupGotoInstance::OPCODE => Self::GroupGotoInstance(GroupGotoInstance::decode(&mut r)?),
            GroupInstanceDifficultyChanged::OPCODE => Self::GroupInstanceDifficultyChanged(GroupInstanceDifficultyChanged::decode(&mut r)?),
            GroupJoinRequest::OPCODE => Self::GroupJoinRequest(GroupJoinRequest::decode(&mut r)?),
            GroupJoinRequested::OPCODE => Self::GroupJoinRequested(GroupJoinRequested::decode(&mut r)?),
            GroupLeaderPhaseChanged::OPCODE => Self::GroupLeaderPhaseChanged(GroupLeaderPhaseChanged::decode(&mut r)?),
            GroupMemberMatchPenalties::OPCODE => Self::GroupMemberMatchPenalties(GroupMemberMatchPenalties::decode(&mut r)?),
            GroupMentorAreaDialogClosed::OPCODE => Self::GroupMentorAreaDialogClosed(GroupMentorAreaDialogClosed::decode(&mut r)?),
            GroupCancelMentoring::OPCODE => Self::GroupCancelMentoring(GroupCancelMentoring::decode(&mut r)?),
            GroupAcceptMentoring::OPCODE => Self::GroupAcceptMentoring(GroupAcceptMentoring::decode(&mut r)?),
            GroupReferral::OPCODE => Self::GroupReferral(GroupReferral::decode(&mut r)?),
            GroupRequestResponse::OPCODE => Self::GroupRequestResponse(GroupRequestResponse::decode(&mut r)?),
            GroupRequestResult::OPCODE => Self::GroupRequestResult(GroupRequestResult::decode(&mut r)?),
            GroupSetMemberOrder::OPCODE => Self::GroupSetMemberOrder(GroupSetMemberOrder::decode(&mut r)?),
            GroupMaxSizeChanged::OPCODE => Self::GroupMaxSizeChanged(GroupMaxSizeChanged::decode(&mut r)?),
            GroupSwapMemberOrder::OPCODE => Self::GroupSwapMemberOrder(GroupSwapMemberOrder::decode(&mut r)?),
            GroupMemberPrimeLevels::OPCODE => Self::GroupMemberPrimeLevels(GroupMemberPrimeLevels::decode(&mut r)?),
            GuildBankItemAdded::OPCODE => Self::GuildBankItemAdded(GuildBankItemAdded::decode(&mut r)?),
            GuildBankItemRemoved::OPCODE => Self::GuildBankItemRemoved(GuildBankItemRemoved::decode(&mut r)?),
            GuildBankMoveItem::OPCODE => Self::GuildBankMoveItem(GuildBankMoveItem::decode(&mut r)?),
            GuildBankTransferItem::OPCODE => Self::GuildBankTransferItem(GuildBankTransferItem::decode(&mut r)?),
            GuildBankItemStackUpdate::OPCODE => Self::GuildBankItemStackUpdate(GuildBankItemStackUpdate::decode(&mut r)?),
            GuildBankOpenTab::OPCODE => Self::GuildBankOpenTab(GuildBankOpenTab::decode(&mut r)?),
            GuildBankTabCountUpdate::OPCODE => Self::GuildBankTabCountUpdate(GuildBankTabCountUpdate::decode(&mut r)?),
            GuildBankTabNamesUpdate::OPCODE => Self::GuildBankTabNamesUpdate(GuildBankTabNamesUpdate::decode(&mut r)?),
            GuildBankTabSnapshot::OPCODE => Self::GuildBankTabSnapshot(GuildBankTabSnapshot::decode(&mut r)?),
            GuildClassificationUpdate::OPCODE => Self::GuildClassificationUpdate(GuildClassificationUpdate::decode(&mut r)?),
            GuildCreate::OPCODE => Self::GuildCreate(GuildCreate::decode(&mut r)?),
            GuildEventLogAdded::OPCODE => Self::GuildEventLogAdded(GuildEventLogAdded::decode(&mut r)?),
            GuildEventLogList::OPCODE => Self::GuildEventLogList(GuildEventLogList::decode(&mut r)?),
            GuildEventLogRemoved::OPCODE => Self::GuildEventLogRemoved(GuildEventLogRemoved::decode(&mut r)?),
            GuildFlagsUpdate::OPCODE => Self::GuildFlagsUpdate(GuildFlagsUpdate::decode(&mut r)?),
            GuildCurrencyAndInfluenceUpdate::OPCODE => Self::GuildCurrencyAndInfluenceUpdate(GuildCurrencyAndInfluenceUpdate::decode(&mut r)?),
            GuildInfoMessageUpdate::OPCODE => Self::GuildInfoMessageUpdate(GuildInfoMessageUpdate::decode(&mut r)?),
            GuildInviteRespond::OPCODE => Self::GuildInviteRespond(GuildInviteRespond::decode(&mut r)?),
            GuildInviteNotify::OPCODE => Self::GuildInviteNotify(GuildInviteNotify::decode(&mut r)?),
            GuildJoined::OPCODE => Self::GuildJoined(GuildJoined::decode(&mut r)?),
            GuildLeft::OPCODE => Self::GuildLeft(GuildLeft::decode(&mut r)?),
            GuildSnapshot::OPCODE => Self::GuildSnapshot(GuildSnapshot::decode(&mut r)?),
            GuildRecruitmentAvailabilityUpdate::OPCODE => Self::GuildRecruitmentAvailabilityUpdate(GuildRecruitmentAvailabilityUpdate::decode(&mut r)?),
            GuildRosterBatch::OPCODE => Self::GuildRosterBatch(GuildRosterBatch::decode(&mut r)?),
            GuildBankWithdrawUpdate::OPCODE => Self::GuildBankWithdrawUpdate(GuildBankWithdrawUpdate::decode(&mut r)?),
            GuildMemberRemoved::OPCODE => Self::GuildMemberRemoved(GuildMemberRemoved::decode(&mut r)?),
            GuildMemberUpdated::OPCODE => Self::GuildMemberUpdated(GuildMemberUpdated::decode(&mut r)?),
            GuildMessageOfTheDayUpdate::OPCODE => Self::GuildMessageOfTheDayUpdate(GuildMessageOfTheDayUpdate::decode(&mut r)?),
            GuildModifyStandard::OPCODE => Self::GuildModifyStandard(GuildModifyStandard::decode(&mut r)?),
            GuildBankTransferMoney::OPCODE => Self::GuildBankTransferMoney(GuildBankTransferMoney::decode(&mut r)?),
            GuildNameplateChange::OPCODE => Self::GuildNameplateChange(GuildNameplateChange::decode(&mut r)?),
            UnitGuildNameplateChanged::OPCODE => Self::UnitGuildNameplateChanged(UnitGuildNameplateChanged::decode(&mut r)?),
            GuildRenamed::OPCODE => Self::GuildRenamed(GuildRenamed::decode(&mut r)?),
            GuildOperation::OPCODE => Self::GuildOperation(GuildOperation::decode(&mut r)?),
            GuildActivatePerk::OPCODE => Self::GuildActivatePerk(GuildActivatePerk::decode(&mut r)?),
            GuildRenameBankTab::OPCODE => Self::GuildRenameBankTab(GuildRenameBankTab::decode(&mut r)?),
            GuildPerkActivated::OPCODE => Self::GuildPerkActivated(GuildPerkActivated::decode(&mut r)?),
            GuildPerkDeactivated::OPCODE => Self::GuildPerkDeactivated(GuildPerkDeactivated::decode(&mut r)?),
            GuildPerkUnlocked::OPCODE => Self::GuildPerkUnlocked(GuildPerkUnlocked::decode(&mut r)?),
            GuildPvpStatsUpdate::OPCODE => Self::GuildPvpStatsUpdate(GuildPvpStatsUpdate::decode(&mut r)?),
            GuildQueueStateChanged::OPCODE => Self::GuildQueueStateChanged(GuildQueueStateChanged::decode(&mut r)?),
            GuildRanksUpdate::OPCODE => Self::GuildRanksUpdate(GuildRanksUpdate::decode(&mut r)?),
            GuildResult::OPCODE => Self::GuildResult(GuildResult::decode(&mut r)?),
            GuildBankResult::OPCODE => Self::GuildBankResult(GuildBankResult::decode(&mut r)?),
            GuildSetStandard::OPCODE => Self::GuildSetStandard(GuildSetStandard::decode(&mut r)?),
            GuildStandardChanged::OPCODE => Self::GuildStandardChanged(GuildStandardChanged::decode(&mut r)?),
            UnitGuildMembershipsUpdate::OPCODE => Self::UnitGuildMembershipsUpdate(UnitGuildMembershipsUpdate::decode(&mut r)?),
            ICCommJoinChannelRequest::OPCODE => Self::ICCommJoinChannelRequest(ICCommJoinChannelRequest::decode(&mut r)?),
            ICCommJoinResult::OPCODE => Self::ICCommJoinResult(ICCommJoinResult::decode(&mut r)?),
            ICCommChannelJoined::OPCODE => Self::ICCommChannelJoined(ICCommChannelJoined::decode(&mut r)?),
            ICCommLeaveChannel::OPCODE => Self::ICCommLeaveChannel(ICCommLeaveChannel::decode(&mut r)?),
            ICCommChannelLeft::OPCODE => Self::ICCommChannelLeft(ICCommChannelLeft::decode(&mut r)?),
            ICCommSendMessage::OPCODE => Self::ICCommSendMessage(ICCommSendMessage::decode(&mut r)?),
            ICCommSendMessageResult::OPCODE => Self::ICCommSendMessageResult(ICCommSendMessageResult::decode(&mut r)?),
            ICCommThrottledNotify::OPCODE => Self::ICCommThrottledNotify(ICCommThrottledNotify::decode(&mut r)?),
            ICCommChannelMessage::OPCODE => Self::ICCommChannelMessage(ICCommChannelMessage::decode(&mut r)?),
            InstanceSetBusy::OPCODE => Self::InstanceSetBusy(InstanceSetBusy::decode(&mut r)?),
            PlaceItemAuctionBid::OPCODE => Self::PlaceItemAuctionBid(PlaceItemAuctionBid::decode(&mut r)?),
            ItemAuctionBidPosted::OPCODE => Self::ItemAuctionBidPosted(ItemAuctionBidPosted::decode(&mut r)?),
            ItemAuctionBidResult::OPCODE => Self::ItemAuctionBidResult(ItemAuctionBidResult::decode(&mut r)?),
            ItemAuctionExpired::OPCODE => Self::ItemAuctionExpired(ItemAuctionExpired::decode(&mut r)?),
            ItemAuctionOutbid::OPCODE => Self::ItemAuctionOutbid(ItemAuctionOutbid::decode(&mut r)?),
            ItemAuctionSearchResults::OPCODE => Self::ItemAuctionSearchResults(ItemAuctionSearchResults::decode(&mut r)?),
            ItemAuctionWon::OPCODE => Self::ItemAuctionWon(ItemAuctionWon::decode(&mut r)?),
            ItemAuctionCancelResult::OPCODE => Self::ItemAuctionCancelResult(ItemAuctionCancelResult::decode(&mut r)?),
            MailItemDeprecationAlert::OPCODE => Self::MailItemDeprecationAlert(MailItemDeprecationAlert::decode(&mut r)?),
            KeyBindingSetData::OPCODE => Self::KeyBindingSetData(KeyBindingSetData::decode(&mut r)?),
            SetCurrentInputKeySet::OPCODE => Self::SetCurrentInputKeySet(SetCurrentInputKeySet::decode(&mut r)?),
            PveLeaderboardData::OPCODE => Self::PveLeaderboardData(PveLeaderboardData::decode(&mut r)?),
            PvpLeaderboardData::OPCODE => Self::PvpLeaderboardData(PvpLeaderboardData::decode(&mut r)?),
            EldanForgeRequest::OPCODE => Self::EldanForgeRequest(EldanForgeRequest::decode(&mut r)?),
            MatchingRatedPvpState::OPCODE => Self::MatchingRatedPvpState(MatchingRatedPvpState::decode(&mut r)?),
            MatchingEligibilityUpdate::OPCODE => Self::MatchingEligibilityUpdate(MatchingEligibilityUpdate::decode(&mut r)?),
            MatchVoteKickInitiate::OPCODE => Self::MatchVoteKickInitiate(MatchVoteKickInitiate::decode(&mut r)?),
            MatchVoteSurrenderInitiate::OPCODE => Self::MatchVoteSurrenderInitiate(MatchVoteSurrenderInitiate::decode(&mut r)?),
            MatchingPenaltyUpdate::OPCODE => Self::MatchingPenaltyUpdate(MatchingPenaltyUpdate::decode(&mut r)?),
            PvpDeathmatchPoolUpdate::OPCODE => Self::PvpDeathmatchPoolUpdate(PvpDeathmatchPoolUpdate::decode(&mut r)?),
            MatchingPvpInactivityAlert::OPCODE => Self::MatchingPvpInactivityAlert(MatchingPvpInactivityAlert::decode(&mut r)?),
            PvpKillNotification::OPCODE => Self::PvpKillNotification(PvpKillNotification::decode(&mut r)?),
            PvpMatchStateInit::OPCODE => Self::PvpMatchStateInit(PvpMatchStateInit::decode(&mut r)?),
            PvpMatchFinished::OPCODE => Self::PvpMatchFinished(PvpMatchFinished::decode(&mut r)?),
            PvpMatchStateUpdate::OPCODE => Self::PvpMatchStateUpdate(PvpMatchStateUpdate::decode(&mut r)?),
            PvpRatingUpdate::OPCODE => Self::PvpRatingUpdate(PvpRatingUpdate::decode(&mut r)?),
            PvpMatchTeamInfo::OPCODE => Self::PvpMatchTeamInfo(PvpMatchTeamInfo::decode(&mut r)?),
            MatchRoleCheckMemberNotice::OPCODE => Self::MatchRoleCheckMemberNotice(MatchRoleCheckMemberNotice::decode(&mut r)?),
            MatchQueueDebugDump::OPCODE => Self::MatchQueueDebugDump(MatchQueueDebugDump::decode(&mut r)?),
            MatchVoteKickCanceled::OPCODE => Self::MatchVoteKickCanceled(MatchVoteKickCanceled::decode(&mut r)?),
            MatchVoteKickFailed::OPCODE => Self::MatchVoteKickFailed(MatchVoteKickFailed::decode(&mut r)?),
            MatchVoteKickBegin::OPCODE => Self::MatchVoteKickBegin(MatchVoteKickBegin::decode(&mut r)?),
            MatchVoteKickResult::OPCODE => Self::MatchVoteKickResult(MatchVoteKickResult::decode(&mut r)?),
            MatchCastVoteKick::OPCODE => Self::MatchCastVoteKick(MatchCastVoteKick::decode(&mut r)?),
            MatchVoteKickSucceeded::OPCODE => Self::MatchVoteKickSucceeded(MatchVoteKickSucceeded::decode(&mut r)?),
            MatchVoteSurrenderEnd::OPCODE => Self::MatchVoteSurrenderEnd(MatchVoteSurrenderEnd::decode(&mut r)?),
            MatchVoteSurrenderBegin::OPCODE => Self::MatchVoteSurrenderBegin(MatchVoteSurrenderBegin::decode(&mut r)?),
            MatchVoteSurrenderResult::OPCODE => Self::MatchVoteSurrenderResult(MatchVoteSurrenderResult::decode(&mut r)?),
            MatchCastVoteSurrender::OPCODE => Self::MatchCastVoteSurrender(MatchCastVoteSurrender::decode(&mut r)?),
            MatchingAverageWaitTimeUpdate::OPCODE => Self::MatchingAverageWaitTimeUpdate(MatchingAverageWaitTimeUpdate::decode(&mut r)?),
            OwnedCommodityOrders::OPCODE => Self::OwnedCommodityOrders(OwnedCommodityOrders::decode(&mut r)?),
            OwnedItemAuctions::OPCODE => Self::OwnedItemAuctions(OwnedItemAuctions::decode(&mut r)?),
            PetCustomizationFailed::OPCODE => Self::PetCustomizationFailed(PetCustomizationFailed::decode(&mut r)?),
            ReportPlayerSpamOrAbuse::OPCODE => Self::ReportPlayerSpamOrAbuse(ReportPlayerSpamOrAbuse::decode(&mut r)?),
            SubmitSupportTicket::OPCODE => Self::SubmitSupportTicket(SubmitSupportTicket::decode(&mut r)?),
            PostCommodityOrder::OPCODE => Self::PostCommodityOrder(PostCommodityOrder::decode(&mut r)?),
            PostCommodityOrderResult::OPCODE => Self::PostCommodityOrderResult(PostCommodityOrderResult::decode(&mut r)?),
            PostItemAuction::OPCODE => Self::PostItemAuction(PostItemAuction::decode(&mut r)?),
            PostItemAuctionResult::OPCODE => Self::PostItemAuctionResult(PostItemAuctionResult::decode(&mut r)?),
            PrimalMatrixStateUpdate::OPCODE => Self::PrimalMatrixStateUpdate(PrimalMatrixStateUpdate::decode(&mut r)?),
            InitiatePTRCharacterCopyInWorld::OPCODE => Self::InitiatePTRCharacterCopyInWorld(InitiatePTRCharacterCopyInWorld::decode(&mut r)?),
            PublicEventBombDropped::OPCODE => Self::PublicEventBombDropped(PublicEventBombDropped::decode(&mut r)?),
            PublicEventBombStatus::OPCODE => Self::PublicEventBombStatus(PublicEventBombStatus::decode(&mut r)?),
            PublicEventObjectiveStartNotify::OPCODE => Self::PublicEventObjectiveStartNotify(PublicEventObjectiveStartNotify::decode(&mut r)?),
            PublicEventRequestScoreboard::OPCODE => Self::PublicEventRequestScoreboard(PublicEventRequestScoreboard::decode(&mut r)?),
            ActivePublicEventState::OPCODE => Self::ActivePublicEventState(ActivePublicEventState::decode(&mut r)?),
            RaidInfoRequest::OPCODE => Self::RaidInfoRequest(RaidInfoRequest::decode(&mut r)?),
            RaidInfoResponse::OPCODE => Self::RaidInfoResponse(RaidInfoResponse::decode(&mut r)?),
            GenericMapNodeState::OPCODE => Self::GenericMapNodeState(GenericMapNodeState::decode(&mut r)?),
            GenericMapNodeSelect::OPCODE => Self::GenericMapNodeSelect(GenericMapNodeSelect::decode(&mut r)?),
            GenericMapShow::OPCODE => Self::GenericMapShow(GenericMapShow::decode(&mut r)?),
            StoryPanelDialogHide::OPCODE => Self::StoryPanelDialogHide(StoryPanelDialogHide::decode(&mut r)?),
            RealmFirstAchievementAnnounce::OPCODE => Self::RealmFirstAchievementAnnounce(RealmFirstAchievementAnnounce::decode(&mut r)?),
            RealmMessages::OPCODE => Self::RealmMessages(RealmMessages::decode(&mut r)?),
            RedeemCREDD::OPCODE => Self::RedeemCREDD(RedeemCREDD::decode(&mut r)?),
            VisualEffectsEnd::OPCODE => Self::VisualEffectsEnd(VisualEffectsEnd::decode(&mut r)?),
            VisualEffectEnd::OPCODE => Self::VisualEffectEnd(VisualEffectEnd::decode(&mut r)?),
            UnitVisualEffectsEnd::OPCODE => Self::UnitVisualEffectsEnd(UnitVisualEffectsEnd::decode(&mut r)?),
            RenameCommunity::OPCODE => Self::RenameCommunity(RenameCommunity::decode(&mut r)?),
            PvpLeaderboardRequest::OPCODE => Self::PvpLeaderboardRequest(PvpLeaderboardRequest::decode(&mut r)?),
            PveLeaderboardRequest::OPCODE => Self::PveLeaderboardRequest(PveLeaderboardRequest::decode(&mut r)?),
            PlayerLevelUpBroadcastRequest::OPCODE => Self::PlayerLevelUpBroadcastRequest(PlayerLevelUpBroadcastRequest::decode(&mut r)?),
            ReturnPendingGift::OPCODE => Self::ReturnPendingGift(ReturnPendingGift::decode(&mut r)?),
            RewardRotationGrantRemove::OPCODE => Self::RewardRotationGrantRemove(RewardRotationGrantRemove::decode(&mut r)?),
            RewardRotationGrantsSnapshot::OPCODE => Self::RewardRotationGrantsSnapshot(RewardRotationGrantsSnapshot::decode(&mut r)?),
            RewardRotationGrantUpdate::OPCODE => Self::RewardRotationGrantUpdate(RewardRotationGrantUpdate::decode(&mut r)?),
            RewardRotationsUpdate::OPCODE => Self::RewardRotationsUpdate(RewardRotationsUpdate::decode(&mut r)?),
            RewardRotationGrantAdd::OPCODE => Self::RewardRotationGrantAdd(RewardRotationGrantAdd::decode(&mut r)?),
            RequestRewardRotationUpdate::OPCODE => Self::RequestRewardRotationUpdate(RequestRewardRotationUpdate::decode(&mut r)?),
            RequestItemAuctions::OPCODE => Self::RequestItemAuctions(RequestItemAuctions::decode(&mut r)?),
            DestinationArrowUpdate::OPCODE => Self::DestinationArrowUpdate(DestinationArrowUpdate::decode(&mut r)?),
            SpellInteractionResult::OPCODE => Self::SpellInteractionResult(SpellInteractionResult::decode(&mut r)?),
            SplineCreate::OPCODE => Self::SplineCreate(SplineCreate::decode(&mut r)?),
            SplineCloneOffset::OPCODE => Self::SplineCloneOffset(SplineCloneOffset::decode(&mut r)?),
            SplineDestroy::OPCODE => Self::SplineDestroy(SplineDestroy::decode(&mut r)?),
            SplineKeepAliveQuery::OPCODE => Self::SplineKeepAliveQuery(SplineKeepAliveQuery::decode(&mut r)?),
            SteamAuthSessionTicket::OPCODE => Self::SteamAuthSessionTicket(SteamAuthSessionTicket::decode(&mut r)?),
            StorefrontCompleteOrderVirtualCurrencyPackage::OPCODE => Self::StorefrontCompleteOrderVirtualCurrencyPackage(StorefrontCompleteOrderVirtualCurrencyPackage::decode(&mut r)?),
            StorefrontPurchaseVirtualCurrencyPackage::OPCODE => Self::StorefrontPurchaseVirtualCurrencyPackage(StorefrontPurchaseVirtualCurrencyPackage::decode(&mut r)?),
            SummonVanityPet::OPCODE => Self::SummonVanityPet(SummonVanityPet::decode(&mut r)?),
            SubmitSuggestion::OPCODE => Self::SubmitSuggestion(SubmitSuggestion::decode(&mut r)?),
            WorldSessionResetTrigger::OPCODE => Self::WorldSessionResetTrigger(WorldSessionResetTrigger::decode(&mut r)?),
            MapTrackedUnitDisable::OPCODE => Self::MapTrackedUnitDisable(MapTrackedUnitDisable::decode(&mut r)?),
            MapTrackedUnitUpdate::OPCODE => Self::MapTrackedUnitUpdate(MapTrackedUnitUpdate::decode(&mut r)?),
            UnitTetherAnchor::OPCODE => Self::UnitTetherAnchor(UnitTetherAnchor::decode(&mut r)?),
            PlayerModifierRemove::OPCODE => Self::PlayerModifierRemove(PlayerModifierRemove::decode(&mut r)?),
            UnitMiniMapMarkerChanged::OPCODE => Self::UnitMiniMapMarkerChanged(UnitMiniMapMarkerChanged::decode(&mut r)?),
            LootItemLootable::OPCODE => Self::LootItemLootable(LootItemLootable::decode(&mut r)?),
            UnitVisibility::OPCODE => Self::UnitVisibility(UnitVisibility::decode(&mut r)?),
            PublicEventUnitSnapshot::OPCODE => Self::PublicEventUnitSnapshot(PublicEventUnitSnapshot::decode(&mut r)?),
            PublicEventUnitDelta::OPCODE => Self::PublicEventUnitDelta(PublicEventUnitDelta::decode(&mut r)?),
            UnitPvpFlagsUpdate::OPCODE => Self::UnitPvpFlagsUpdate(UnitPvpFlagsUpdate::decode(&mut r)?),
            UnitLinkTargetUpdate::OPCODE => Self::UnitLinkTargetUpdate(UnitLinkTargetUpdate::decode(&mut r)?),
            PlayerModifierSet::OPCODE => Self::PlayerModifierSet(PlayerModifierSet::decode(&mut r)?),
            CharacterEntitlementUpdate::OPCODE => Self::CharacterEntitlementUpdate(CharacterEntitlementUpdate::decode(&mut r)?),
            UnitExperienceGainList::OPCODE => Self::UnitExperienceGainList(UnitExperienceGainList::decode(&mut r)?),
            UnitIdListUpdate::OPCODE => Self::UnitIdListUpdate(UnitIdListUpdate::decode(&mut r)?),
            UnitGroupChanged::OPCODE => Self::UnitGroupChanged(UnitGroupChanged::decode(&mut r)?),
            UnitAuxiliaryValueUpdate::OPCODE => Self::UnitAuxiliaryValueUpdate(UnitAuxiliaryValueUpdate::decode(&mut r)?),
            UnitTaggerUpdate::OPCODE => Self::UnitTaggerUpdate(UnitTaggerUpdate::decode(&mut r)?),
            UnitHealthCeiling::OPCODE => Self::UnitHealthCeiling(UnitHealthCeiling::decode(&mut r)?),
            UnitHealthFloor::OPCODE => Self::UnitHealthFloor(UnitHealthFloor::decode(&mut r)?),
            SpellCastWithServiceToken::OPCODE => Self::SpellCastWithServiceToken(SpellCastWithServiceToken::decode(&mut r)?),
            WarPartyBossTokensUpdate::OPCODE => Self::WarPartyBossTokensUpdate(WarPartyBossTokensUpdate::decode(&mut r)?),
            WarPartyMatchResults::OPCODE => Self::WarPartyMatchResults(WarPartyMatchResults::decode(&mut r)?),
            WarPartyListBossTokensRequest::OPCODE => Self::WarPartyListBossTokensRequest(WarPartyListBossTokensRequest::decode(&mut r)?),
            WarplotBattleStateUpdate::OPCODE => Self::WarplotBattleStateUpdate(WarplotBattleStateUpdate::decode(&mut r)?),
            WhoRequest::OPCODE => Self::WhoRequest(WhoRequest::decode(&mut r)?),
            WhoResponse::OPCODE => Self::WhoResponse(WhoResponse::decode(&mut r)?),
            ZoneMapUpdateHexGroup::OPCODE => Self::ZoneMapUpdateHexGroup(ZoneMapUpdateHexGroup::decode(&mut r)?),
            AccountEntitlements::OPCODE => Self::AccountEntitlements(AccountEntitlements::decode(&mut r)?),
            AccountItemCooldowns::OPCODE => Self::AccountItemCooldowns(AccountItemCooldowns::decode(&mut r)?),
            AccountWeeklyOmnibits::OPCODE => Self::AccountWeeklyOmnibits(AccountWeeklyOmnibits::decode(&mut r)?),
            AccountPrivilegeRestrictionUpdate::OPCODE => Self::AccountPrivilegeRestrictionUpdate(AccountPrivilegeRestrictionUpdate::decode(&mut r)?),
            AccountSupportTicketResult::OPCODE => Self::AccountSupportTicketResult(AccountSupportTicketResult::decode(&mut r)?),
            AccountItemCooldownUpdate::OPCODE => Self::AccountItemCooldownUpdate(AccountItemCooldownUpdate::decode(&mut r)?),
            AccountPendingItemRemove::OPCODE => Self::AccountPendingItemRemove(AccountPendingItemRemove::decode(&mut r)?),
            AccountWalletUpdate::OPCODE => Self::AccountWalletUpdate(AccountWalletUpdate::decode(&mut r)?),
            CharacterGenericUnlockList::OPCODE => Self::CharacterGenericUnlockList(CharacterGenericUnlockList::decode(&mut r)?),
            CharacterGenericUnlockAdded::OPCODE => Self::CharacterGenericUnlockAdded(CharacterGenericUnlockAdded::decode(&mut r)?),
            AccountGenericUnlockAdded::OPCODE => Self::AccountGenericUnlockAdded(AccountGenericUnlockAdded::decode(&mut r)?),
            AccountGenericUnlockSnapshot::OPCODE => Self::AccountGenericUnlockSnapshot(AccountGenericUnlockSnapshot::decode(&mut r)?),
            GenericUnlockResult::OPCODE => Self::GenericUnlockResult(GenericUnlockResult::decode(&mut r)?),
            StoreError::OPCODE => Self::StoreError(StoreError::decode(&mut r)?),
            StoreCompleteOrderVirtualCurrencyPackageResult::OPCODE => Self::StoreCompleteOrderVirtualCurrencyPackageResult(StoreCompleteOrderVirtualCurrencyPackageResult::decode(&mut r)?),
            StorePurchaseVirtualCurrencyPackageResult::OPCODE => Self::StorePurchaseVirtualCurrencyPackageResult(StorePurchaseVirtualCurrencyPackageResult::decode(&mut r)?),
            _ => return Err(DecodeError::UnknownOpcode(opcode)),
        };
        r.finish()?;
        Ok(m)
    }

    pub fn opcode(&self) -> u16 {
        match self {
            Self::Ping(_) => Ping::OPCODE,
            Self::Pong(_) => Pong::OPCODE,
            Self::NoOp(_) => NoOp::OPCODE,
            Self::ServerHello(_) => ServerHello::OPCODE,
            Self::MaxCharacterLevelAchieved(_) => MaxCharacterLevelAchieved::OPCODE,
            Self::WorldEntered(_) => WorldEntered::OPCODE,
            Self::PetSpawned(_) => PetSpawned::OPCODE,
            Self::ActionBarPetCommand(_) => ActionBarPetCommand::OPCODE,
            Self::InboundPregameEnvelope(_) => InboundPregameEnvelope::OPCODE,
            Self::ItemTraders(_) => ItemTraders::OPCODE,
            Self::LogoutUpdate(_) => LogoutUpdate::OPCODE,
            Self::CastIndexedAction(_) => CastIndexedAction::OPCODE,
            Self::ActivateTarget(_) => ActivateTarget::OPCODE,
            Self::ActivateUnit(_) => ActivateUnit::OPCODE,
            Self::CastTableSpell(_) => CastTableSpell::OPCODE,
            Self::CastAbilitySlot(_) => CastAbilitySlot::OPCODE,
            Self::CastAbilitySlotAtPosition(_) => CastAbilitySlotAtPosition::OPCODE,
            Self::CastSpell(_) => CastSpell::OPCODE,
            Self::WorldEntryPrepare(_) => WorldEntryPrepare::OPCODE,
            Self::AchievementList(_) => AchievementList::OPCODE,
            Self::AchievementUpdate(_) => AchievementUpdate::OPCODE,
            Self::ItemCreatedFloater(_) => ItemCreatedFloater::OPCODE,
            Self::RequestActionSetChanges(_) => RequestActionSetChanges::OPCODE,
            Self::ActionSetCacheClear(_) => ActionSetCacheClear::OPCODE,
            Self::ActivateUnitNoSpell(_) => ActivateUnitNoSpell::OPCODE,
            Self::BankQuickMoveRequest(_) => BankQuickMoveRequest::OPCODE,
            Self::FriendshipSetLock(_) => FriendshipSetLock::OPCODE,
            Self::BuybackItemAdded(_) => BuybackItemAdded::OPCODE,
            Self::VendorBuyback(_) => VendorBuyback::OPCODE,
            Self::BuybackItemList(_) => BuybackItemList::OPCODE,
            Self::BuybackItemRemoved(_) => BuybackItemRemoved::OPCODE,
            Self::VendorBuy(_) => VendorBuy::OPCODE,
            Self::LogoutRequest(_) => LogoutRequest::OPCODE,
            Self::LogoutConfirm(_) => LogoutConfirm::OPCODE,
            Self::DuelCancelWarning(_) => DuelCancelWarning::OPCODE,
            Self::StunBreakoutInput(_) => StunBreakoutInput::OPCODE,
            Self::StunBreakoutDirection(_) => StunBreakoutDirection::OPCODE,
            Self::ChallengeActionRequest(_) => ChallengeActionRequest::OPCODE,
            Self::ChallengeEventNotify(_) => ChallengeEventNotify::OPCODE,
            Self::ChallengeStateList(_) => ChallengeStateList::OPCODE,
            Self::SetResidencePrivacy(_) => SetResidencePrivacy::OPCODE,
            Self::CloseInstanceSettings(_) => CloseInstanceSettings::OPCODE,
            Self::ClientOptionFlags(_) => ClientOptionFlags::OPCODE,
            Self::PublicEventEnd(_) => PublicEventEnd::OPCODE,
            Self::ConvertResource(_) => ConvertResource::OPCODE,
            Self::CostumeUpdate(_) => CostumeUpdate::OPCODE,
            Self::CostumeList(_) => CostumeList::OPCODE,
            Self::CharacterCreateResult(_) => CharacterCreateResult::OPCODE,
            Self::LootCurrencyNotice(_) => LootCurrencyNotice::OPCODE,
            Self::Dash(_) => Dash::OPCODE,
            Self::ZoneCompletionSnapshot(_) => ZoneCompletionSnapshot::OPCODE,
            Self::ZoneCompletionUpdate(_) => ZoneCompletionUpdate::OPCODE,
            Self::ZoneCompletionJournalUpdate(_) => ZoneCompletionJournalUpdate::OPCODE,
            Self::HeldKeyReport(_) => HeldKeyReport::OPCODE,
            Self::TargetPlayerResurrectCast(_) => TargetPlayerResurrectCast::OPCODE,
            Self::CharacterDeleteResult(_) => CharacterDeleteResult::OPCODE,
            Self::CharacterDisabled(_) => CharacterDisabled::OPCODE,
            Self::DuelAccept(_) => DuelAccept::OPCODE,
            Self::DuelDecline(_) => DuelDecline::OPCODE,
            Self::DuelForfeit(_) => DuelForfeit::OPCODE,
            Self::DuelErrorNotify(_) => DuelErrorNotify::OPCODE,
            Self::DuelInitiate(_) => DuelInitiate::OPCODE,
            Self::ScanBotDismiss(_) => ScanBotDismiss::OPCODE,
            Self::WorldSettings(_) => WorldSettings::OPCODE,
            Self::WorldLoaded(_) => WorldLoaded::OPCODE,
            Self::PathNodeActivate(_) => PathNodeActivate::OPCODE,
            Self::PowerMapCollected(_) => PowerMapCollected::OPCODE,
            Self::PowerMapStarted(_) => PowerMapStarted::OPCODE,
            Self::PowerMapEntered(_) => PowerMapEntered::OPCODE,
            Self::PowerMapExited(_) => PowerMapExited::OPCODE,
            Self::PowerMapFailed(_) => PowerMapFailed::OPCODE,
            Self::PowerMapStartRequest(_) => PowerMapStartRequest::OPCODE,
            Self::PowerMapWaiting(_) => PowerMapWaiting::OPCODE,
            Self::FallReport(_) => FallReport::OPCODE,
            Self::BelowWorldReport(_) => BelowWorldReport::OPCODE,
            Self::CharacterFlagsUpdate(_) => CharacterFlagsUpdate::OPCODE,
            Self::TaxiTravel(_) => TaxiTravel::OPCODE,
            Self::GenericError(_) => GenericError::OPCODE,
            Self::HazardNotify(_) => HazardNotify::OPCODE,
            Self::HazardStateUpdate(_) => HazardStateUpdate::OPCODE,
            Self::HazardRegionMarkersUpdate(_) => HazardRegionMarkersUpdate::OPCODE,
            Self::HousingIdentifiers(_) => HousingIdentifiers::OPCODE,
            Self::GenericErrorForUnit(_) => GenericErrorForUnit::OPCODE,
            Self::ItemAdd(_) => ItemAdd::OPCODE,
            Self::PublicEventJoin(_) => PublicEventJoin::OPCODE,
            Self::PublicEventLeave(_) => PublicEventLeave::OPCODE,
            Self::DuelLeftArea(_) => DuelLeftArea::OPCODE,
            Self::CreateOptionList(_) => CreateOptionList::OPCODE,
            Self::CharacterList(_) => CharacterList::OPCODE,
            Self::LootBindCheck(_) => LootBindCheck::OPCODE,
            Self::MailDelete(_) => MailDelete::OPCODE,
            Self::MailMarkRead(_) => MailMarkRead::OPCODE,
            Self::MailPayCod(_) => MailPayCod::OPCODE,
            Self::MailReturn(_) => MailReturn::OPCODE,
            Self::MailTakeAll(_) => MailTakeAll::OPCODE,
            Self::MailTakeAttachment(_) => MailTakeAttachment::OPCODE,
            Self::MailTakeMoney(_) => MailTakeMoney::OPCODE,
            Self::MountUnlocked(_) => MountUnlocked::OPCODE,
            Self::ItemToSupplySatchel(_) => ItemToSupplySatchel::OPCODE,
            Self::PetCustomizationSnapshot(_) => PetCustomizationSnapshot::OPCODE,
            Self::PetCustomizationUpdate(_) => PetCustomizationUpdate::OPCODE,
            Self::PublicEventObjectiveSnapshot(_) => PublicEventObjectiveSnapshot::OPCODE,
            Self::PublicEventObjectiveStateUpdate(_) => PublicEventObjectiveStateUpdate::OPCODE,
            Self::PublicEventAuxValueUpdate(_) => PublicEventAuxValueUpdate::OPCODE,
            Self::PublicEventTimerUpdate(_) => PublicEventTimerUpdate::OPCODE,
            Self::PublicEventSelfStatsUpdate(_) => PublicEventSelfStatsUpdate::OPCODE,
            Self::PublicEventSingleStatUpdate(_) => PublicEventSingleStatUpdate::OPCODE,
            Self::RealmTransfer(_) => RealmTransfer::OPCODE,
            Self::ItemRemove(_) => ItemRemove::OPCODE,
            Self::ItemDeleteRequest(_) => ItemDeleteRequest::OPCODE,
            Self::AbilityItemRemove(_) => AbilityItemRemove::OPCODE,
            Self::CharacterRenameResult(_) => CharacterRenameResult::OPCODE,
            Self::VendorRepair(_) => VendorRepair::OPCODE,
            Self::CorpseLootInteractRequest(_) => CorpseLootInteractRequest::OPCODE,
            Self::LootRequest(_) => LootRequest::OPCODE,
            Self::RespecAmps(_) => RespecAmps::OPCODE,
            Self::AmpRespecResult(_) => AmpRespecResult::OPCODE,
            Self::InstanceResetError(_) => InstanceResetError::OPCODE,
            Self::InstanceResetSingleResult(_) => InstanceResetSingleResult::OPCODE,
            Self::ResurrectRequest(_) => ResurrectRequest::OPCODE,
            Self::CasterResurrectedPlayer(_) => CasterResurrectedPlayer::OPCODE,
            Self::KnockdownBreak(_) => KnockdownBreak::OPCODE,
            Self::LootRollChoice(_) => LootRollChoice::OPCODE,
            Self::ItemSalvageRequest(_) => ItemSalvageRequest::OPCODE,
            Self::ScanBotAction(_) => ScanBotAction::OPCODE,
            Self::CharacterSelectFail(_) => CharacterSelectFail::OPCODE,
            Self::SelectInstanceSettings(_) => SelectInstanceSettings::OPCODE,
            Self::InstanceSettingsDialog(_) => InstanceSettingsDialog::OPCODE,
            Self::VendorSell(_) => VendorSell::OPCODE,
            Self::VendorSellJunk(_) => VendorSellJunk::OPCODE,
            Self::MailSend(_) => MailSend::OPCODE,
            Self::AbilityPoints(_) => AbilityPoints::OPCODE,
            Self::ActionBarShortcutSet(_) => ActionBarShortcutSet::OPCODE,
            Self::ActionBarShortcutDynamic(_) => ActionBarShortcutDynamic::OPCODE,
            Self::ActionBarShortcutBar(_) => ActionBarShortcutBar::OPCODE,
            Self::BindPointSet(_) => BindPointSet::OPCODE,
            Self::SetIgnoreDuelRequests(_) => SetIgnoreDuelRequests::OPCODE,
            Self::SetSpec(_) => SetSpec::OPCODE,
            Self::SpecChanged(_) => SpecChanged::OPCODE,
            Self::ContextSpellShortcut(_) => ContextSpellShortcut::OPCODE,
            Self::SetWeaponSheathed(_) => SetWeaponSheathed::OPCODE,
            Self::TutorialPopup(_) => TutorialPopup::OPCODE,
            Self::AbilityUpdate(_) => AbilityUpdate::OPCODE,
            Self::ItemSplitRequest(_) => ItemSplitRequest::OPCODE,
            Self::ItemStackCount(_) => ItemStackCount::OPCODE,
            Self::ScanBotSummon(_) => ScanBotSummon::OPCODE,
            Self::ItemMoveRequest(_) => ItemMoveRequest::OPCODE,
            Self::ItemFromSupplySatchel(_) => ItemFromSupplySatchel::OPCODE,
            Self::TargetUnitChanged(_) => TargetUnitChanged::OPCODE,
            Self::TaxiNodeUnlocked(_) => TaxiNodeUnlocked::OPCODE,
            Self::TaxiNodesCleared(_) => TaxiNodesCleared::OPCODE,
            Self::TaxiNodeList(_) => TaxiNodeList::OPCODE,
            Self::UnitTitleUpdate(_) => UnitTitleUpdate::OPCODE,
            Self::CharacterTitleChange(_) => CharacterTitleChange::OPCODE,
            Self::CharacterTitleList(_) => CharacterTitleList::OPCODE,
            Self::P2PTradeAcceptInvite(_) => P2PTradeAcceptInvite::OPCODE,
            Self::P2PTradeAddItem(_) => P2PTradeAddItem::OPCODE,
            Self::P2PTradeItemAdded(_) => P2PTradeItemAdded::OPCODE,
            Self::P2PTradeCancel(_) => P2PTradeCancel::OPCODE,
            Self::P2PTradeCommitToggle(_) => P2PTradeCommitToggle::OPCODE,
            Self::P2PTradeDeclineInvite(_) => P2PTradeDeclineInvite::OPCODE,
            Self::P2PTradeInitiate(_) => P2PTradeInitiate::OPCODE,
            Self::P2PTradeInvite(_) => P2PTradeInvite::OPCODE,
            Self::P2PTradeRemoveItem(_) => P2PTradeRemoveItem::OPCODE,
            Self::P2PTradeItemRemoved(_) => P2PTradeItemRemoved::OPCODE,
            Self::P2PTradeResult(_) => P2PTradeResult::OPCODE,
            Self::P2PTradeSetMoney(_) => P2PTradeSetMoney::OPCODE,
            Self::P2PTradeMoneyChange(_) => P2PTradeMoneyChange::OPCODE,
            Self::SupplySatchelCount(_) => SupplySatchelCount::OPCODE,
            Self::AssignLocalPlayer(_) => AssignLocalPlayer::OPCODE,
            Self::ActionSet(_) => ActionSet::OPCODE,
            Self::StanceChanged(_) => StanceChanged::OPCODE,
            Self::AbilityBook(_) => AbilityBook::OPCODE,
            Self::AmpPowerUpdate(_) => AmpPowerUpdate::OPCODE,
            Self::CommitAmpSpec(_) => CommitAmpSpec::OPCODE,
            Self::AmpList(_) => AmpList::OPCODE,
            Self::ReputationChange(_) => ReputationChange::OPCODE,
            Self::ItemDurability(_) => ItemDurability::OPCODE,
            Self::PathXp(_) => PathXp::OPCODE,
            Self::ResurrectOptions(_) => ResurrectOptions::OPCODE,
            Self::ExperienceGained(_) => ExperienceGained::OPCODE,
            Self::LootVacuumRequest(_) => LootVacuumRequest::OPCODE,
            Self::DismountRequest(_) => DismountRequest::OPCODE,
            Self::VehicleBoardRequest(_) => VehicleBoardRequest::OPCODE,
            Self::PlayerControlState(_) => PlayerControlState::OPCODE,
            Self::MapZoneExploreBitmap(_) => MapZoneExploreBitmap::OPCODE,
            Self::ChatChannelAction(_) => ChatChannelAction::OPCODE,
            Self::ChatChannelMemberFlags(_) => ChatChannelMemberFlags::OPCODE,
            Self::ChatChannelJoinResult(_) => ChatChannelJoinResult::OPCODE,
            Self::ChatChannelJoined(_) => ChatChannelJoined::OPCODE,
            Self::ChatChannelLeft(_) => ChatChannelLeft::OPCODE,
            Self::ChatChannelMemberList(_) => ChatChannelMemberList::OPCODE,
            Self::ChatMessageAccepted(_) => ChatMessageAccepted::OPCODE,
            Self::ChatSend(_) => ChatSend::OPCODE,
            Self::ChatSystemTextId(_) => ChatSystemTextId::OPCODE,
            Self::ChatMessage(_) => ChatMessage::OPCODE,
            Self::ChatSystemText(_) => ChatSystemText::OPCODE,
            Self::ChatResult(_) => ChatResult::OPCODE,
            Self::ChatWhisperSend(_) => ChatWhisperSend::OPCODE,
            Self::ChatWhisperFailed(_) => ChatWhisperFailed::OPCODE,
            Self::ChatZoneChanged(_) => ChatZoneChanged::OPCODE,
            Self::CinematicStart(_) => CinematicStart::OPCODE,
            Self::CinematicActorAttach(_) => CinematicActorAttach::OPCODE,
            Self::CinematicAudioListener(_) => CinematicAudioListener::OPCODE,
            Self::CinematicCameraAttach(_) => CinematicCameraAttach::OPCODE,
            Self::CinematicCameraVector(_) => CinematicCameraVector::OPCODE,
            Self::CinematicCameraSpline(_) => CinematicCameraSpline::OPCODE,
            Self::CinematicCameraTransition(_) => CinematicCameraTransition::OPCODE,
            Self::CinematicCameraUnit(_) => CinematicCameraUnit::OPCODE,
            Self::CinematicCamera(_) => CinematicCamera::OPCODE,
            Self::CinematicWorldInput(_) => CinematicWorldInput::OPCODE,
            Self::CinematicFullScreenEffect(_) => CinematicFullScreenEffect::OPCODE,
            Self::CinematicClientMissile(_) => CinematicClientMissile::OPCODE,
            Self::CinematicVisualEffect(_) => CinematicVisualEffect::OPCODE,
            Self::CinematicActorDestroy(_) => CinematicActorDestroy::OPCODE,
            Self::CinematicActorDetach(_) => CinematicActorDetach::OPCODE,
            Self::CinematicExitRelease(_) => CinematicExitRelease::OPCODE,
            Self::CinematicActorVisibility(_) => CinematicActorVisibility::OPCODE,
            Self::CinematicGameCameraAngles(_) => CinematicGameCameraAngles::OPCODE,
            Self::CinematicHold(_) => CinematicHold::OPCODE,
            Self::CinematicFullScreenEffectEnd(_) => CinematicFullScreenEffectEnd::OPCODE,
            Self::CinematicClientMissileEnd(_) => CinematicClientMissileEnd::OPCODE,
            Self::CinematicVisualEffectEnd(_) => CinematicVisualEffectEnd::OPCODE,
            Self::CinematicTimelineOffset(_) => CinematicTimelineOffset::OPCODE,
            Self::CinematicScene(_) => CinematicScene::OPCODE,
            Self::CinematicActor(_) => CinematicActor::OPCODE,
            Self::CinematicStoryPanelHide(_) => CinematicStoryPanelHide::OPCODE,
            Self::CinematicText(_) => CinematicText::OPCODE,
            Self::CinematicAmbientEffects(_) => CinematicAmbientEffects::OPCODE,
            Self::CinematicImmediateAngles(_) => CinematicImmediateAngles::OPCODE,
            Self::CinematicEndNow(_) => CinematicEndNow::OPCODE,
            Self::CinematicLetterbox(_) => CinematicLetterbox::OPCODE,
            Self::CinematicActorSpline(_) => CinematicActorSpline::OPCODE,
            Self::CinematicActorAngle(_) => CinematicActorAngle::OPCODE,
            Self::CinematicActorMode(_) => CinematicActorMode::OPCODE,
            Self::CinematicBegin(_) => CinematicBegin::OPCODE,
            Self::ClaimPendingItemGroup(_) => ClaimPendingItemGroup::OPCODE,
            Self::InteractionClose(_) => InteractionClose::OPCODE,
            Self::PregameKeepAlive(_) => PregameKeepAlive::OPCODE,
            Self::EncryptedEnvelope(_) => EncryptedEnvelope::OPCODE,
            Self::CombatLog(_) => CombatLog::OPCODE,
            Self::CostumeSaveRequest(_) => CostumeSaveRequest::OPCODE,
            Self::SetActiveCostumeIndex(_) => SetActiveCostumeIndex::OPCODE,
            Self::CostumeSaveResult(_) => CostumeSaveResult::OPCODE,
            Self::CostumeItemUnlockSingleResult(_) => CostumeItemUnlockSingleResult::OPCODE,
            Self::CostumeUnlockedItemsSnapshot(_) => CostumeUnlockedItemsSnapshot::OPCODE,
            Self::CharacterCreate(_) => CharacterCreate::OPCODE,
            Self::PlainEnvelope(_) => PlainEnvelope::OPCODE,
            Self::CharacterInitialize(_) => CharacterInitialize::OPCODE,
            Self::RegisterWorldUnit(_) => RegisterWorldUnit::OPCODE,
            Self::AccountStatus(_) => AccountStatus::OPCODE,
            Self::CharacterDelete(_) => CharacterDelete::OPCODE,
            Self::UnitDestroy(_) => UnitDestroy::OPCODE,
            Self::DialogOpened(_) => DialogOpened::OPCODE,
            Self::DialogStart(_) => DialogStart::OPCODE,
            Self::DialogEnd(_) => DialogEnd::OPCODE,
            Self::ServerLuaEvent(_) => ServerLuaEvent::OPCODE,
            Self::QuestAbandon(_) => QuestAbandon::OPCODE,
            Self::QuestAccept(_) => QuestAccept::OPCODE,
            Self::QuestState(_) => QuestState::OPCODE,
            Self::QuestComplete(_) => QuestComplete::OPCODE,
            Self::QuestIgnore(_) => QuestIgnore::OPCODE,
            Self::QuestInit(_) => QuestInit::OPCODE,
            Self::QuestMentioned(_) => QuestMentioned::OPCODE,
            Self::QuestObjectiveProgress(_) => QuestObjectiveProgress::OPCODE,
            Self::QuestPeriodicReset(_) => QuestPeriodicReset::OPCODE,
            Self::QuestShareOffer(_) => QuestShareOffer::OPCODE,
            Self::QuestTrack(_) => QuestTrack::OPCODE,
            Self::QuestRetry(_) => QuestRetry::OPCODE,
            Self::EnterWorldHandoff(_) => EnterWorldHandoff::OPCODE,
            Self::Emote(_) => Emote::OPCODE,
            Self::UnitEmote(_) => UnitEmote::OPCODE,
            Self::CostumeForgetUnlockedItem(_) => CostumeForgetUnlockedItem::OPCODE,
            Self::WorldEnvelope(_) => WorldEnvelope::OPCODE,
            Self::FriendshipAddByIdentity(_) => FriendshipAddByIdentity::OPCODE,
            Self::FriendshipAddByName(_) => FriendshipAddByName::OPCODE,
            Self::FriendshipAdded(_) => FriendshipAdded::OPCODE,
            Self::FriendshipInvitesSnapshot(_) => FriendshipInvitesSnapshot::OPCODE,
            Self::FriendshipInviteRemoved(_) => FriendshipInviteRemoved::OPCODE,
            Self::FriendshipInviteRespond(_) => FriendshipInviteRespond::OPCODE,
            Self::FriendshipInvitesMarkSeen(_) => FriendshipInvitesMarkSeen::OPCODE,
            Self::FriendshipSnapshot(_) => FriendshipSnapshot::OPCODE,
            Self::FriendshipRemoveByIdentity(_) => FriendshipRemoveByIdentity::OPCODE,
            Self::FriendshipRemoveByName(_) => FriendshipRemoveByName::OPCODE,
            Self::FriendshipRemoved(_) => FriendshipRemoved::OPCODE,
            Self::FriendshipResult(_) => FriendshipResult::OPCODE,
            Self::FriendshipOnlineStatusUpdate(_) => FriendshipOnlineStatusUpdate::OPCODE,
            Self::FortunesFlipCardRequest(_) => FortunesFlipCardRequest::OPCODE,
            Self::FortunesCardFlipUpdate(_) => FortunesCardFlipUpdate::OPCODE,
            Self::FortunesErrorOrStatus(_) => FortunesErrorOrStatus::OPCODE,
            Self::FortunesSessionAndDrawResult(_) => FortunesSessionAndDrawResult::OPCODE,
            Self::FortunesLootPoolSnapshot(_) => FortunesLootPoolSnapshot::OPCODE,
            Self::FortunesOpenSessionRequest(_) => FortunesOpenSessionRequest::OPCODE,
            Self::FortunesSpendCoinRequest(_) => FortunesSpendCoinRequest::OPCODE,
            Self::RealmRedirect(_) => RealmRedirect::OPCODE,
            Self::InboundWorldEnvelope(_) => InboundWorldEnvelope::OPCODE,
            Self::RealmBroadcast(_) => RealmBroadcast::OPCODE,
            Self::LoginBlob(_) => LoginBlob::OPCODE,
            Self::GroupMemberAdded(_) => GroupMemberAdded::OPCODE,
            Self::GroupSetFlags(_) => GroupSetFlags::OPCODE,
            Self::GroupSetMemberFlags(_) => GroupSetMemberFlags::OPCODE,
            Self::GroupFlagsChanged(_) => GroupFlagsChanged::OPCODE,
            Self::GroupSetInstanceDifficulty(_) => GroupSetInstanceDifficulty::OPCODE,
            Self::GroupInvite(_) => GroupInvite::OPCODE,
            Self::GroupInviteResponse(_) => GroupInviteResponse::OPCODE,
            Self::GroupInviteResult(_) => GroupInviteResult::OPCODE,
            Self::GroupInvited(_) => GroupInvited::OPCODE,
            Self::GroupJoined(_) => GroupJoined::OPCODE,
            Self::GroupKick(_) => GroupKick::OPCODE,
            Self::GroupLeave(_) => GroupLeave::OPCODE,
            Self::GroupLeft(_) => GroupLeft::OPCODE,
            Self::GroupSetLootRules(_) => GroupSetLootRules::OPCODE,
            Self::GroupLootRulesChanged(_) => GroupLootRulesChanged::OPCODE,
            Self::GroupSetTargetMarker(_) => GroupSetTargetMarker::OPCODE,
            Self::GroupMemberFlagsChanged(_) => GroupMemberFlagsChanged::OPCODE,
            Self::GroupActionResult(_) => GroupActionResult::OPCODE,
            Self::GroupPromote(_) => GroupPromote::OPCODE,
            Self::GroupLeaderChanged(_) => GroupLeaderChanged::OPCODE,
            Self::GroupReadyCheckStart(_) => GroupReadyCheckStart::OPCODE,
            Self::GroupReadyCheckStarted(_) => GroupReadyCheckStarted::OPCODE,
            Self::GroupMemberRemoved(_) => GroupMemberRemoved::OPCODE,
            Self::GroupTargetMarkerSet(_) => GroupTargetMarkerSet::OPCODE,
            Self::QuestShareResponse(_) => QuestShareResponse::OPCODE,
            Self::QuestShare(_) => QuestShare::OPCODE,
            Self::QuestShareResult(_) => QuestShareResult::OPCODE,
            Self::GroupMemberStats(_) => GroupMemberStats::OPCODE,
            Self::GroupMemberPlace(_) => GroupMemberPlace::OPCODE,
            Self::GroupMemberPositions(_) => GroupMemberPositions::OPCODE,
            Self::AbilityButton(_) => AbilityButton::OPCODE,
            Self::HousingPlacedResidences(_) => HousingPlacedResidences::OPCODE,
            Self::HousingDecorRecords(_) => HousingDecorRecords::OPCODE,
            Self::HousingResidenceRecords(_) => HousingResidenceRecords::OPCODE,
            Self::HousingPlotRecords(_) => HousingPlotRecords::OPCODE,
            Self::HousingDecorPropTransform(_) => HousingDecorPropTransform::OPCODE,
            Self::DepositDecorItem(_) => DepositDecorItem::OPCODE,
            Self::RequestCommunityRemoveResidence(_) => RequestCommunityRemoveResidence::OPCODE,
            Self::CrateAllDecor(_) => CrateAllDecor::OPCODE,
            Self::HousingUnsent04ED(_) => HousingUnsent04ED::OPCODE,
            Self::DonateDecorToCommunity(_) => DonateDecorToCommunity::OPCODE,
            Self::HousingHarvestItemsSent(_) => HousingHarvestItemsSent::OPCODE,
            Self::HousingNeighborhoodName(_) => HousingNeighborhoodName::OPCODE,
            Self::HousingUnsent0504(_) => HousingUnsent0504::OPCODE,
            Self::HousingNeighborhoodRecords(_) => HousingNeighborhoodRecords::OPCODE,
            Self::HousingNeighborRecords(_) => HousingNeighborRecords::OPCODE,
            Self::HousingPlugCatalog(_) => HousingPlugCatalog::OPCODE,
            Self::ModifyResidenceDecor(_) => ModifyResidenceDecor::OPCODE,
            Self::UpdateHousingDecor(_) => UpdateHousingDecor::OPCODE,
            Self::UpdateInteriorWallpaper(_) => UpdateInteriorWallpaper::OPCODE,
            Self::SetResidenceOptions(_) => SetResidenceOptions::OPCODE,
            Self::UpdateHousingPlug(_) => UpdateHousingPlug::OPCODE,
            Self::InviteHousingNeighbor(_) => InviteHousingNeighbor::OPCODE,
            Self::AnswerNeighborInvite(_) => AnswerNeighborInvite::OPCODE,
            Self::HousingNeighborInvite(_) => HousingNeighborInvite::OPCODE,
            Self::EvictHousingNeighbor(_) => EvictHousingNeighbor::OPCODE,
            Self::HousingNeighborEntry0516(_) => HousingNeighborEntry0516::OPCODE,
            Self::SetNeighborPermission(_) => SetNeighborPermission::OPCODE,
            Self::HousingNeighborUpdate(_) => HousingNeighborUpdate::OPCODE,
            Self::HousingPlotDecorCrated(_) => HousingPlotDecorCrated::OPCODE,
            Self::HousingUnsent0522(_) => HousingUnsent0522::OPCODE,
            Self::HousingUnsent0523(_) => HousingUnsent0523::OPCODE,
            Self::RequestPlugCatalog(_) => RequestPlugCatalog::OPCODE,
            Self::HousingCommunitySearchRecords(_) => HousingCommunitySearchRecords::OPCODE,
            Self::HousingResidenceSearchRecords(_) => HousingResidenceSearchRecords::OPCODE,
            Self::RenameResidence(_) => RenameResidence::OPCODE,
            Self::RequestHousingPlacedResidences(_) => RequestHousingPlacedResidences::OPCODE,
            Self::RequestCommunityPlacement(_) => RequestCommunityPlacement::OPCODE,
            Self::RequestRandomCommunityList(_) => RequestRandomCommunityList::OPCODE,
            Self::RequestRandomResidenceList(_) => RequestRandomResidenceList::OPCODE,
            Self::RequestReturnHome(_) => RequestReturnHome::OPCODE,
            Self::HousingUnnamed052F(_) => HousingUnnamed052F::OPCODE,
            Self::VisitHousingResidence(_) => VisitHousingResidence::OPCODE,
            Self::HousingResidencePrivilege(_) => HousingResidencePrivilege::OPCODE,
            Self::HousingResult(_) => HousingResult::OPCODE,
            Self::SetCommunityPrivacy(_) => SetCommunityPrivacy::OPCODE,
            Self::BindHousingDecorUnit(_) => BindHousingDecorUnit::OPCODE,
            Self::HousingPlotPresentationUpdate(_) => HousingPlotPresentationUpdate::OPCODE,
            Self::SetResidenceEditMode(_) => SetResidenceEditMode::OPCODE,
            Self::InspectUnitRequest(_) => InspectUnitRequest::OPCODE,
            Self::InspectUnitResponse(_) => InspectUnitResponse::OPCODE,
            Self::ItemFlags(_) => ItemFlags::OPCODE,
            Self::ItemSwap(_) => ItemSwap::OPCODE,
            Self::ItemMove(_) => ItemMove::OPCODE,
            Self::ItemOperationError(_) => ItemOperationError::OPCODE,
            Self::ItemInstanceData(_) => ItemInstanceData::OPCODE,
            Self::ItemMultipliers(_) => ItemMultipliers::OPCODE,
            Self::ItemSlotValues(_) => ItemSlotValues::OPCODE,
            Self::InputKeySetRequest(_) => InputKeySetRequest::OPCODE,
            Self::LeavePendingRemovalInstance(_) => LeavePendingRemovalInstance::OPCODE,
            Self::SessionAuth(_) => SessionAuth::OPCODE,
            Self::LoginFlag(_) => LoginFlag::OPCODE,
            Self::LoginRequest(_) => LoginRequest::OPCODE,
            Self::LeaveWorld(_) => LeaveWorld::OPCODE,
            Self::CharacterInfoRequest(_) => CharacterInfoRequest::OPCODE,
            Self::CharacterNameReply(_) => CharacterNameReply::OPCODE,
            Self::CharacterInfoReply(_) => CharacterInfoReply::OPCODE,
            Self::MailActionResult(_) => MailActionResult::OPCODE,
            Self::MailList(_) => MailList::OPCODE,
            Self::MailRemoved(_) => MailRemoved::OPCODE,
            Self::MailAttachmentTaken(_) => MailAttachmentTaken::OPCODE,
            Self::MatchingRoleCheckResponse(_) => MatchingRoleCheckResponse::OPCODE,
            Self::LeaveAllQueues(_) => LeaveAllQueues::OPCODE,
            Self::LeaveQueue(_) => LeaveQueue::OPCODE,
            Self::LeaveQueueAsGroup(_) => LeaveQueueAsGroup::OPCODE,
            Self::MatchReadyCancel(_) => MatchReadyCancel::OPCODE,
            Self::MatchFinished(_) => MatchFinished::OPCODE,
            Self::MatchEntered(_) => MatchEntered::OPCODE,
            Self::MatchExited(_) => MatchExited::OPCODE,
            Self::MatchReadyInProgress(_) => MatchReadyInProgress::OPCODE,
            Self::MatchJoined(_) => MatchJoined::OPCODE,
            Self::MatchReadyResponse(_) => MatchReadyResponse::OPCODE,
            Self::MatchReady(_) => MatchReady::OPCODE,
            Self::PendingMemberUpdate(_) => PendingMemberUpdate::OPCODE,
            Self::LookForMatchReplacements(_) => LookForMatchReplacements::OPCODE,
            Self::LeaveGame(_) => LeaveGame::OPCODE,
            Self::MatchLeft(_) => MatchLeft::OPCODE,
            Self::QueueJoined(_) => QueueJoined::OPCODE,
            Self::QueueResult(_) => QueueResult::OPCODE,
            Self::QueueState(_) => QueueState::OPCODE,
            Self::QueueForMatch(_) => QueueForMatch::OPCODE,
            Self::RoleCheckStarted(_) => RoleCheckStarted::OPCODE,
            Self::MatchLookingForReplacements(_) => MatchLookingForReplacements::OPCODE,
            Self::QueuePartyForMatch(_) => QueuePartyForMatch::OPCODE,
            Self::QueueRandomMatch(_) => QueueRandomMatch::OPCODE,
            Self::QueueRandomPartyMatch(_) => QueueRandomPartyMatch::OPCODE,
            Self::StopLookingForMatchReplacements(_) => StopLookingForMatchReplacements::OPCODE,
            Self::MatchStoppedLookingForReplacements(_) => MatchStoppedLookingForReplacements::OPCODE,
            Self::TransferIntoMatch(_) => TransferIntoMatch::OPCODE,
            Self::MovementControlMode(_) => MovementControlMode::OPCODE,
            Self::ControlAck(_) => ControlAck::OPCODE,
            Self::SetControlledUnit(_) => SetControlledUnit::OPCODE,
            Self::ClientUnitCommands(_) => ClientUnitCommands::OPCODE,
            Self::UnitCommands(_) => UnitCommands::OPCODE,
            Self::ControlRevoked(_) => ControlRevoked::OPCODE,
            Self::ZoneChanged(_) => ZoneChanged::OPCODE,
            Self::ClientOptionValue(_) => ClientOptionValue::OPCODE,
            Self::LoginFailure(_) => LoginFailure::OPCODE,
            Self::DisabledGameplaySystems(_) => DisabledGameplaySystems::OPCODE,
            Self::PrerequisiteFailure(_) => PrerequisiteFailure::OPCODE,
            Self::ExperimentationOpen(_) => ExperimentationOpen::OPCODE,
            Self::ScanBotState(_) => ScanBotState::OPCODE,
            Self::ExperimentationSolved(_) => ExperimentationSolved::OPCODE,
            Self::SettlerBuildResult(_) => SettlerBuildResult::OPCODE,
            Self::SettlerDepotOpen(_) => SettlerDepotOpen::OPCODE,
            Self::SettlerHubStatus(_) => SettlerHubStatus::OPCODE,
            Self::SettlerHubReward(_) => SettlerHubReward::OPCODE,
            Self::SettlerBuildTier(_) => SettlerBuildTier::OPCODE,
            Self::SettlerGroupStatus(_) => SettlerGroupStatus::OPCODE,
            Self::SettlerImprovementUsed(_) => SettlerImprovementUsed::OPCODE,
            Self::SettlerInfrastructureComplete(_) => SettlerInfrastructureComplete::OPCODE,
            Self::SettlerInfrastructureUpdate(_) => SettlerInfrastructureUpdate::OPCODE,
            Self::SettlerInfrastructureStarted(_) => SettlerInfrastructureStarted::OPCODE,
            Self::SoldierBuildOpen(_) => SoldierBuildOpen::OPCODE,
            Self::SoldierOrdersText(_) => SoldierOrdersText::OPCODE,
            Self::SoldierHoldoutUnitAdd(_) => SoldierHoldoutUnitAdd::OPCODE,
            Self::SoldierHoldoutNextWave(_) => SoldierHoldoutNextWave::OPCODE,
            Self::SoldierHoldoutUnitRemove(_) => SoldierHoldoutUnitRemove::OPCODE,
            Self::SoldierHoldoutStatus(_) => SoldierHoldoutStatus::OPCODE,
            Self::SoldierHoldoutEnd(_) => SoldierHoldoutEnd::OPCODE,
            Self::SoldierBuildRequest(_) => SoldierBuildRequest::OPCODE,
            Self::SoldierWhackAMoleBurrows(_) => SoldierWhackAMoleBurrows::OPCODE,
            Self::SoldierHoldoutDeath(_) => SoldierHoldoutDeath::OPCODE,
            Self::SoldierBuildCredits(_) => SoldierBuildCredits::OPCODE,
            Self::SoldierTowerBuilt(_) => SoldierTowerBuilt::OPCODE,
            Self::CancelPendingWorldRemoval0687(_) => CancelPendingWorldRemoval0687::OPCODE,
            Self::CancelPendingWorldRemoval0688(_) => CancelPendingWorldRemoval0688::OPCODE,
            Self::PendingWorldRemovalWarning(_) => PendingWorldRemovalWarning::OPCODE,
            Self::ActionBarUnitPetCommand(_) => ActionBarUnitPetCommand::OPCODE,
            Self::ScanBotName(_) => ScanBotName::OPCODE,
            Self::PetFlairUnlocked(_) => PetFlairUnlocked::OPCODE,
            Self::PetSetStance(_) => PetSetStance::OPCODE,
            Self::PetStanceChanged(_) => PetStanceChanged::OPCODE,
            Self::PlayedTimeRequest(_) => PlayedTimeRequest::OPCODE,
            Self::PlayedTimeResponse(_) => PlayedTimeResponse::OPCODE,
            Self::PathChangeRequest(_) => PathChangeRequest::OPCODE,
            Self::PathChangeResult(_) => PathChangeResult::OPCODE,
            Self::PathRefresh(_) => PathRefresh::OPCODE,
            Self::PathEpisodeSnapshot(_) => PathEpisodeSnapshot::OPCODE,
            Self::ScavengerClueUnitRemove(_) => ScavengerClueUnitRemove::OPCODE,
            Self::ScavengerClueRemove(_) => ScavengerClueRemove::OPCODE,
            Self::ScavengerClueLocation(_) => ScavengerClueLocation::OPCODE,
            Self::ScavengerClueUnits(_) => ScavengerClueUnits::OPCODE,
            Self::PathMissionsUnlocked(_) => PathMissionsUnlocked::OPCODE,
            Self::PathMissionUpdate(_) => PathMissionUpdate::OPCODE,
            Self::PathInitialization(_) => PathInitialization::OPCODE,
            Self::PathUnlockRequest(_) => PathUnlockRequest::OPCODE,
            Self::PathUnlockResult(_) => PathUnlockResult::OPCODE,
            Self::PathSetCurrentEpisode(_) => PathSetCurrentEpisode::OPCODE,
            Self::PTRCharacterCopy(_) => PTRCharacterCopy::OPCODE,
            Self::PTRCharacterCopyQueued(_) => PTRCharacterCopyQueued::OPCODE,
            Self::PublicEventCastVote(_) => PublicEventCastVote::OPCODE,
            Self::PublicEventVoteStart(_) => PublicEventVoteStart::OPCODE,
            Self::PublicEventVoteEnd(_) => PublicEventVoteEnd::OPCODE,
            Self::PublicEventVoteSync(_) => PublicEventVoteSync::OPCODE,
            Self::PublicEventVoteTallied(_) => PublicEventVoteTallied::OPCODE,
            Self::QueueFinished(_) => QueueFinished::OPCODE,
            Self::QueueStatus(_) => QueueStatus::OPCODE,
            Self::RandomRollRequest(_) => RandomRollRequest::OPCODE,
            Self::RandomRollResult(_) => RandomRollResult::OPCODE,
            Self::CinematicCameraVectorReport(_) => CinematicCameraVectorReport::OPCODE,
            Self::CinematicCameraSplineReport(_) => CinematicCameraSplineReport::OPCODE,
            Self::CinematicCameraUnitReport(_) => CinematicCameraUnitReport::OPCODE,
            Self::CinematicState(_) => CinematicState::OPCODE,
            Self::CinematicWhiteOutFinished(_) => CinematicWhiteOutFinished::OPCODE,
            Self::LocalizedFloater(_) => LocalizedFloater::OPCODE,
            Self::CommunicatorText(_) => CommunicatorText::OPCODE,
            Self::UnitSay(_) => UnitSay::OPCODE,
            Self::UnitDialogBlocked(_) => UnitDialogBlocked::OPCODE,
            Self::CommunicatorMessage(_) => CommunicatorMessage::OPCODE,
            Self::StoryPanelById(_) => StoryPanelById::OPCODE,
            Self::StoryPanelText(_) => StoryPanelText::OPCODE,
            Self::UnitYell(_) => UnitYell::OPCODE,
            Self::RealmList(_) => RealmList::OPCODE,
            Self::RealmTransferResult(_) => RealmTransferResult::OPCODE,
            Self::PetDespawned(_) => PetDespawned::OPCODE,
            Self::CharacterRename(_) => CharacterRename::OPCODE,
            Self::SetCharacterTitle(_) => SetCharacterTitle::OPCODE,
            Self::ClaimDailyLoginRewards(_) => ClaimDailyLoginRewards::OPCODE,
            Self::OpenFortunesWorldNotify(_) => OpenFortunesWorldNotify::OPCODE,
            Self::ClaimPremiumLockboxKey(_) => ClaimPremiumLockboxKey::OPCODE,
            Self::RealmJoinRedirect(_) => RealmJoinRedirect::OPCODE,
            Self::RealmListRefreshRequest(_) => RealmListRefreshRequest::OPCODE,
            Self::ResetInstancesSlashRequest(_) => ResetInstancesSlashRequest::OPCODE,
            Self::RewardTrackEntryUpdate(_) => RewardTrackEntryUpdate::OPCODE,
            Self::ClaimRewardTrackPoint(_) => ClaimRewardTrackPoint::OPCODE,
            Self::ChooseActiveRewardTrack(_) => ChooseActiveRewardTrack::OPCODE,
            Self::RewardTracksSnapshot(_) => RewardTracksSnapshot::OPCODE,
            Self::RewardTrackProgressUpdate(_) => RewardTrackProgressUpdate::OPCODE,
            Self::CharacterSelect(_) => CharacterSelect::OPCODE,
            Self::SelectRealm(_) => SelectRealm::OPCODE,
            Self::CharacterListRequest(_) => CharacterListRequest::OPCODE,
            Self::SetInteraction(_) => SetInteraction::OPCODE,
            Self::PetSetFlairInSlot(_) => PetSetFlairInSlot::OPCODE,
            Self::LootList(_) => LootList::OPCODE,
            Self::SpellGo(_) => SpellGo::OPCODE,
            Self::SpellEffectRemoved(_) => SpellEffectRemoved::OPCODE,
            Self::SpellReflectedDamage(_) => SpellReflectedDamage::OPCODE,
            Self::PlayerEffectRemoved(_) => PlayerEffectRemoved::OPCODE,
            Self::SpellEffectDamageList(_) => SpellEffectDamageList::OPCODE,
            Self::SpellFinishWithReason(_) => SpellFinishWithReason::OPCODE,
            Self::SpellFailed(_) => SpellFailed::OPCODE,
            Self::SpellTargetResults(_) => SpellTargetResults::OPCODE,
            Self::SpellCastResult(_) => SpellCastResult::OPCODE,
            Self::SpellStartOwn(_) => SpellStartOwn::OPCODE,
            Self::SpellFinish(_) => SpellFinish::OPCODE,
            Self::SpellStart(_) => SpellStart::OPCODE,
            Self::CancelCast(_) => CancelCast::OPCODE,
            Self::CancelBuff(_) => CancelBuff::OPCODE,
            Self::SpellCooldown(_) => SpellCooldown::OPCODE,
            Self::SpellCooldownsCleared(_) => SpellCooldownsCleared::OPCODE,
            Self::SpellTargetDurationReset(_) => SpellTargetDurationReset::OPCODE,
            Self::SpellTargetStacks(_) => SpellTargetStacks::OPCODE,
            Self::SpellTargetsRemoved(_) => SpellTargetsRemoved::OPCODE,
            Self::SpellEffectDuration(_) => SpellEffectDuration::OPCODE,
            Self::SpellTargetStackRemoved(_) => SpellTargetStackRemoved::OPCODE,
            Self::SpellThresholdClear(_) => SpellThresholdClear::OPCODE,
            Self::SpellThresholdCancel(_) => SpellThresholdCancel::OPCODE,
            Self::SpellThresholdStart(_) => SpellThresholdStart::OPCODE,
            Self::SpellThresholdUpdate(_) => SpellThresholdUpdate::OPCODE,
            Self::SpellTargetAdded(_) => SpellTargetAdded::OPCODE,
            Self::SpellTargetEffectsExpired(_) => SpellTargetEffectsExpired::OPCODE,
            Self::StorefrontGiftOffer(_) => StorefrontGiftOffer::OPCODE,
            Self::StorefrontPurchaseOffer(_) => StorefrontPurchaseOffer::OPCODE,
            Self::StorefrontCatalogRequest(_) => StorefrontCatalogRequest::OPCODE,
            Self::StorefrontHistoryRequest(_) => StorefrontHistoryRequest::OPCODE,
            Self::ReportBug(_) => ReportBug::OPCODE,
            Self::SupportStuck(_) => SupportStuck::OPCODE,
            Self::TakeAccountItem(_) => TakeAccountItem::OPCODE,
            Self::TaxiLanding(_) => TaxiLanding::OPCODE,
            Self::ServerTimeOfDay(_) => ServerTimeOfDay::OPCODE,
            Self::CraftingAdditive(_) => CraftingAdditive::OPCODE,
            Self::ProfessionModifiers(_) => ProfessionModifiers::OPCODE,
            Self::CraftingAbandon(_) => CraftingAbandon::OPCODE,
            Self::TradeskillPickTalent(_) => TradeskillPickTalent::OPCODE,
            Self::CraftingCompleteCircuit(_) => CraftingCompleteCircuit::OPCODE,
            Self::CraftingComplete(_) => CraftingComplete::OPCODE,
            Self::CraftingCraftItemCatalyst(_) => CraftingCraftItemCatalyst::OPCODE,
            Self::CraftingCraftItem(_) => CraftingCraftItem::OPCODE,
            Self::CraftingFinish(_) => CraftingFinish::OPCODE,
            Self::CraftingCurrentCraft(_) => CraftingCurrentCraft::OPCODE,
            Self::ProfessionsLoad(_) => ProfessionsLoad::OPCODE,
            Self::TradeskillLearn(_) => TradeskillLearn::OPCODE,
            Self::TradeskillResetTalents(_) => TradeskillResetTalents::OPCODE,
            Self::RuneSlotAdd(_) => RuneSlotAdd::OPCODE,
            Self::RuneSlotClear(_) => RuneSlotClear::OPCODE,
            Self::RuneInstall(_) => RuneInstall::OPCODE,
            Self::RuneSlotReroll(_) => RuneSlotReroll::OPCODE,
            Self::TradeskillSigilResult(_) => TradeskillSigilResult::OPCODE,
            Self::SchematicRemoveLearned(_) => SchematicRemoveLearned::OPCODE,
            Self::SchematicAddLearned(_) => SchematicAddLearned::OPCODE,
            Self::ProfessionUpdate(_) => ProfessionUpdate::OPCODE,
            Self::TradeskillRelearnCooldown(_) => TradeskillRelearnCooldown::OPCODE,
            Self::RealmTransferDestinations(_) => RealmTransferDestinations::OPCODE,
            Self::VehiclePassengerAdded(_) => VehiclePassengerAdded::OPCODE,
            Self::PlayUnitVoiceSound(_) => PlayUnitVoiceSound::OPCODE,
            Self::UnitAware(_) => UnitAware::OPCODE,
            Self::UnitCCStateSet(_) => UnitCCStateSet::OPCODE,
            Self::UnitCCStateRemove(_) => UnitCCStateRemove::OPCODE,
            Self::UnitDisplayFlags(_) => UnitDisplayFlags::OPCODE,
            Self::UnitDeathState(_) => UnitDeathState::OPCODE,
            Self::DuelAccepted(_) => DuelAccepted::OPCODE,
            Self::DuelFinished(_) => DuelFinished::OPCODE,
            Self::DuelBegin(_) => DuelBegin::OPCODE,
            Self::DuelRequest(_) => DuelRequest::OPCODE,
            Self::UnitEvaded(_) => UnitEvaded::OPCODE,
            Self::UnitCombatState(_) => UnitCombatState::OPCODE,
            Self::UnitMountLink(_) => UnitMountLink::OPCODE,
            Self::LootOwnerCleared(_) => LootOwnerCleared::OPCODE,
            Self::LootRollChoiceNotice(_) => LootRollChoiceNotice::OPCODE,
            Self::LootRollResult(_) => LootRollResult::OPCODE,
            Self::UnitDestroyedByEvent(_) => UnitDestroyedByEvent::OPCODE,
            Self::LootItemNotice(_) => LootItemNotice::OPCODE,
            Self::UnitScanCreatureInfo(_) => UnitScanCreatureInfo::OPCODE,
            Self::UnitScanState(_) => UnitScanState::OPCODE,
            Self::UnitScanSpecimenSurvey(_) => UnitScanSpecimenSurvey::OPCODE,
            Self::UnitScanFieldStudy(_) => UnitScanFieldStudy::OPCODE,
            Self::UnitSettlerImprovementInfo(_) => UnitSettlerImprovementInfo::OPCODE,
            Self::SettlerHubValues(_) => SettlerHubValues::OPCODE,
            Self::UnitPath(_) => UnitPath::OPCODE,
            Self::VehiclePassengerRemoved(_) => VehiclePassengerRemoved::OPCODE,
            Self::UnitIndexedValue(_) => UnitIndexedValue::OPCODE,
            Self::UnitStealth(_) => UnitStealth::OPCODE,
            Self::UnitUnaware(_) => UnitUnaware::OPCODE,
            Self::UnitModelUpdate(_) => UnitModelUpdate::OPCODE,
            Self::UnitTargetThreat(_) => UnitTargetThreat::OPCODE,
            Self::TargetThreatList(_) => TargetThreatList::OPCODE,
            Self::UnitThreatEntry(_) => UnitThreatEntry::OPCODE,
            Self::VendorItems(_) => VendorItems::OPCODE,
            Self::CostumeUnlockItemFromInventory(_) => CostumeUnlockItemFromInventory::OPCODE,
            Self::AbilityCharges(_) => AbilityCharges::OPCODE,
            Self::PlayerCounterUpdate(_) => PlayerCounterUpdate::OPCODE,
            Self::RewardProperties(_) => RewardProperties::OPCODE,
            Self::PlayerHealth(_) => PlayerHealth::OPCODE,
            Self::UnitItemVisuals(_) => UnitItemVisuals::OPCODE,
            Self::UnitAffiliationUpdate(_) => UnitAffiliationUpdate::OPCODE,
            Self::UnitStatFloat(_) => UnitStatFloat::OPCODE,
            Self::UnitHealth(_) => UnitHealth::OPCODE,
            Self::UnitStatInteger(_) => UnitStatInteger::OPCODE,
            Self::UnitProperties(_) => UnitProperties::OPCODE,
            Self::UnitPostureStateUpdate(_) => UnitPostureStateUpdate::OPCODE,
            Self::UnitStatMax(_) => UnitStatMax::OPCODE,
            Self::ItemUseRequest(_) => ItemUseRequest::OPCODE,
            Self::AccountCurrencyList(_) => AccountCurrencyList::OPCODE,
            Self::AccountCurrencyUpdate(_) => AccountCurrencyUpdate::OPCODE,
            Self::AccountItemList(_) => AccountItemList::OPCODE,
            Self::DailyLoginRewardState(_) => DailyLoginRewardState::OPCODE,
            Self::AccountOperationResults(_) => AccountOperationResults::OPCODE,
            Self::AccountEntitlementUpdate(_) => AccountEntitlementUpdate::OPCODE,
            Self::AccountItemAdd(_) => AccountItemAdd::OPCODE,
            Self::AccountPendingItemAdd(_) => AccountPendingItemAdd::OPCODE,
            Self::AccountPendingItemsClear(_) => AccountPendingItemsClear::OPCODE,
            Self::AccountPendingItemsList(_) => AccountPendingItemsList::OPCODE,
            Self::AccountItemRemove(_) => AccountItemRemove::OPCODE,
            Self::AccountPendingItemGroupRemove(_) => AccountPendingItemGroupRemove::OPCODE,
            Self::AccountTier(_) => AccountTier::OPCODE,
            Self::StoreCatalogReady(_) => StoreCatalogReady::OPCODE,
            Self::StoreCatalogHeader(_) => StoreCatalogHeader::OPCODE,
            Self::StoreCatalogUpdated(_) => StoreCatalogUpdated::OPCODE,
            Self::StoreCatalogOffers(_) => StoreCatalogOffers::OPCODE,
            Self::StorePurchaseOfferResult(_) => StorePurchaseOfferResult::OPCODE,
            Self::StoreGiftOfferResult(_) => StoreGiftOfferResult::OPCODE,
            Self::StorePurchaseHistory(_) => StorePurchaseHistory::OPCODE,
            Self::MovementSendIntervalUpdate(_) => MovementSendIntervalUpdate::OPCODE,
            Self::CancelCommodityOrder(_) => CancelCommodityOrder::OPCODE,
            Self::CancelItemAuction(_) => CancelItemAuction::OPCODE,
            Self::ChallengeSharedPrompt(_) => ChallengeSharedPrompt::OPCODE,
            Self::ChallengeShareTimedOut(_) => ChallengeShareTimedOut::OPCODE,
            Self::LootMasterAssign(_) => LootMasterAssign::OPCODE,
            Self::ItemCharges(_) => ItemCharges::OPCODE,
            Self::HideInstanceGameModeDialog(_) => HideInstanceGameModeDialog::OPCODE,
            Self::ElderPointsLimitReached(_) => ElderPointsLimitReached::OPCODE,
            Self::CountdownTimer(_) => CountdownTimer::OPCODE,
            Self::GalacticArchiveReset(_) => GalacticArchiveReset::OPCODE,
            Self::GalacticArchiveUnlockRequest(_) => GalacticArchiveUnlockRequest::OPCODE,
            Self::GalacticArchiveArticleUpdate(_) => GalacticArchiveArticleUpdate::OPCODE,
            Self::GalacticArchiveSetViewed(_) => GalacticArchiveSetViewed::OPCODE,
            Self::ShowGuildHolomark(_) => ShowGuildHolomark::OPCODE,
            Self::SetPlayerPreferenceOption(_) => SetPlayerPreferenceOption::OPCODE,
            Self::QuestObjectiveLocationUpdate(_) => QuestObjectiveLocationUpdate::OPCODE,
            Self::PublicEventLiveStatsUpdate(_) => PublicEventLiveStatsUpdate::OPCODE,
            Self::PublicEventLocationUpdate(_) => PublicEventLocationUpdate::OPCODE,
            Self::PublicEventObjectiveSecondaryUpdate(_) => PublicEventObjectiveSecondaryUpdate::OPCODE,
            Self::PublicEventObjectiveRegionUpdate(_) => PublicEventObjectiveRegionUpdate::OPCODE,
            Self::PublicEventTeamChange(_) => PublicEventTeamChange::OPCODE,
            Self::PveRatingUpdate(_) => PveRatingUpdate::OPCODE,
            Self::PvpFlagCooldownClear(_) => PvpFlagCooldownClear::OPCODE,
            Self::PvpFlagCooldownSet(_) => PvpFlagCooldownSet::OPCODE,
            Self::PvpRatingSnapshot(_) => PvpRatingSnapshot::OPCODE,
            Self::RapidTransportRequest(_) => RapidTransportRequest::OPCODE,
            Self::CommitCharacterCustomization(_) => CommitCharacterCustomization::OPCODE,
            Self::RepairItemCompleted(_) => RepairItemCompleted::OPCODE,
            Self::ResetSingleInstance(_) => ResetSingleInstance::OPCODE,
            Self::ShowInstanceRestrictedDialog(_) => ShowInstanceRestrictedDialog::OPCODE,
            Self::SetClassInnateAbilityIndex(_) => SetClassInnateAbilityIndex::OPCODE,
            Self::PlayerPhaseMasks(_) => PlayerPhaseMasks::OPCODE,
            Self::QuestWorldStateUpdate(_) => QuestWorldStateUpdate::OPCODE,
            Self::TogglePvpFlags(_) => TogglePvpFlags::OPCODE,
            Self::PlayAlertSound(_) => PlayAlertSound::OPCODE,
            Self::ActivateToggledSpell(_) => ActivateToggledSpell::OPCODE,
            Self::Sprint(_) => Sprint::OPCODE,
            Self::UnitTaggedByMe(_) => UnitTaggedByMe::OPCODE,
            Self::ElderPointsGained(_) => ElderPointsGained::OPCODE,
            Self::VanityPetUnlocked(_) => VanityPetUnlocked::OPCODE,
            Self::PlayerPrimeLevels(_) => PlayerPrimeLevels::OPCODE,
            Self::ChatChannelJoinRequest(_) => ChatChannelJoinRequest::OPCODE,
            Self::ChatChannelKick(_) => ChatChannelKick::OPCODE,
            Self::ChatChannelLeave(_) => ChatChannelLeave::OPCODE,
            Self::ChatChannelSetModerator(_) => ChatChannelSetModerator::OPCODE,
            Self::ChatChannelSetMute(_) => ChatChannelSetMute::OPCODE,
            Self::ChatChannelPassOwner(_) => ChatChannelPassOwner::OPCODE,
            Self::ChatChannelSetPassword(_) => ChatChannelSetPassword::OPCODE,
            Self::ChatChannelRequestMembers(_) => ChatChannelRequestMembers::OPCODE,
            Self::PetFlairCleared(_) => PetFlairCleared::OPCODE,
            Self::ClientEventTelemetry(_) => ClientEventTelemetry::OPCODE,
            Self::ClientDiagnosticReport(_) => ClientDiagnosticReport::OPCODE,
            Self::ClientRenderProfilerStats(_) => ClientRenderProfilerStats::OPCODE,
            Self::NetworkBandwidthStats(_) => NetworkBandwidthStats::OPCODE,
            Self::ClientFramePerformanceStats(_) => ClientFramePerformanceStats::OPCODE,
            Self::SetClientOptionFlags(_) => SetClientOptionFlags::OPCODE,
            Self::SetCombatLogDisableFlags(_) => SetCombatLogDisableFlags::OPCODE,
            Self::CommodityOrderFilledPartial(_) => CommodityOrderFilledPartial::OPCODE,
            Self::CommodityOrderRemoved(_) => CommodityOrderRemoved::OPCODE,
            Self::CommodityInfoResults(_) => CommodityInfoResults::OPCODE,
            Self::CommunityRenameResult(_) => CommunityRenameResult::OPCODE,
            Self::ContractGoodQualityChanged(_) => ContractGoodQualityChanged::OPCODE,
            Self::CostumeItemUnlockBatchResult(_) => CostumeItemUnlockBatchResult::OPCODE,
            Self::UnitVisualEffects(_) => UnitVisualEffects::OPCODE,
            Self::UnitVisualEffect(_) => UnitVisualEffect::OPCODE,
            Self::UnitVisualGroup(_) => UnitVisualGroup::OPCODE,
            Self::CancelCREDDOrder(_) => CancelCREDDOrder::OPCODE,
            Self::RequestCREDDExchangeInfo(_) => RequestCREDDExchangeInfo::OPCODE,
            Self::CustomerSurveyRequest(_) => CustomerSurveyRequest::OPCODE,
            Self::CustomerSurveySendResult(_) => CustomerSurveySendResult::OPCODE,
            Self::FriendshipAccountAddByEmail(_) => FriendshipAccountAddByEmail::OPCODE,
            Self::FriendshipAccountAddByUpgrade(_) => FriendshipAccountAddByUpgrade::OPCODE,
            Self::FriendshipAccountCharacterOnlineUpdate(_) => FriendshipAccountCharacterOnlineUpdate::OPCODE,
            Self::FriendshipAccountCharacterOffline(_) => FriendshipAccountCharacterOffline::OPCODE,
            Self::FriendshipSetPublicDisplayName(_) => FriendshipSetPublicDisplayName::OPCODE,
            Self::FriendshipAccountDisplayNameUpdate(_) => FriendshipAccountDisplayNameUpdate::OPCODE,
            Self::FriendshipAccountSetPrivateData(_) => FriendshipAccountSetPrivateData::OPCODE,
            Self::FriendshipSetIgnoreStrangerInvites(_) => FriendshipSetIgnoreStrangerInvites::OPCODE,
            Self::FriendshipAccountInvitesSnapshot(_) => FriendshipAccountInvitesSnapshot::OPCODE,
            Self::FriendshipAccountInviteRemoved(_) => FriendshipAccountInviteRemoved::OPCODE,
            Self::FriendshipAccountInviteRespond(_) => FriendshipAccountInviteRespond::OPCODE,
            Self::FriendshipAccountInviteMarkSeen(_) => FriendshipAccountInviteMarkSeen::OPCODE,
            Self::FriendshipAccountFriendsSnapshot(_) => FriendshipAccountFriendsSnapshot::OPCODE,
            Self::FriendshipAccountLocationUpdate(_) => FriendshipAccountLocationUpdate::OPCODE,
            Self::FriendshipAccountPersonalFlagsUpdate(_) => FriendshipAccountPersonalFlagsUpdate::OPCODE,
            Self::FriendshipAccountPersonalStatusSnapshot(_) => FriendshipAccountPersonalStatusSnapshot::OPCODE,
            Self::FriendshipSetAccountPresenceState(_) => FriendshipSetAccountPresenceState::OPCODE,
            Self::FriendshipAccountPresenceUpdate(_) => FriendshipAccountPresenceUpdate::OPCODE,
            Self::FriendshipSetPublicNote(_) => FriendshipSetPublicNote::OPCODE,
            Self::FriendshipAccountPublicNoteUpdate(_) => FriendshipAccountPublicNoteUpdate::OPCODE,
            Self::FriendshipAccountPrivateNoteUpdate(_) => FriendshipAccountPrivateNoteUpdate::OPCODE,
            Self::FriendshipAccountRemove(_) => FriendshipAccountRemove::OPCODE,
            Self::FriendshipAccountRemoved(_) => FriendshipAccountRemoved::OPCODE,
            Self::FriendshipAccountLastOnlineUpdate(_) => FriendshipAccountLastOnlineUpdate::OPCODE,
            Self::FriendshipAccountCharacterLevelUpdate(_) => FriendshipAccountCharacterLevelUpdate::OPCODE,
            Self::FriendshipSetAutoResponseMessages(_) => FriendshipSetAutoResponseMessages::OPCODE,
            Self::FriendshipGetLocationsRequest(_) => FriendshipGetLocationsRequest::OPCODE,
            Self::FriendshipLocationsResponse(_) => FriendshipLocationsResponse::OPCODE,
            Self::FriendshipCharacterLevelUpdate(_) => FriendshipCharacterLevelUpdate::OPCODE,
            Self::FriendshipSetNoteByIdentity(_) => FriendshipSetNoteByIdentity::OPCODE,
            Self::FriendshipSetNoteByName(_) => FriendshipSetNoteByName::OPCODE,
            Self::FriendshipNoteUpdated(_) => FriendshipNoteUpdated::OPCODE,
            Self::FriendshipTypeUpdated(_) => FriendshipTypeUpdated::OPCODE,
            Self::ServerConsoleCommand(_) => ServerConsoleCommand::OPCODE,
            Self::RequestCommodityInfo(_) => RequestCommodityInfo::OPCODE,
            Self::RequestCREDDHistory(_) => RequestCREDDHistory::OPCODE,
            Self::RequestOwnedCommodityOrders(_) => RequestOwnedCommodityOrders::OPCODE,
            Self::RequestOwnedItemAuctions(_) => RequestOwnedItemAuctions::OPCODE,
            Self::GiftPendingItemGroupToAccount(_) => GiftPendingItemGroupToAccount::OPCODE,
            Self::GiftPendingItemGroupToCharacter(_) => GiftPendingItemGroupToCharacter::OPCODE,
            Self::ConfirmPartialUnlockRequest(_) => ConfirmPartialUnlockRequest::OPCODE,
            Self::GroupGotoInstance(_) => GroupGotoInstance::OPCODE,
            Self::GroupInstanceDifficultyChanged(_) => GroupInstanceDifficultyChanged::OPCODE,
            Self::GroupJoinRequest(_) => GroupJoinRequest::OPCODE,
            Self::GroupJoinRequested(_) => GroupJoinRequested::OPCODE,
            Self::GroupLeaderPhaseChanged(_) => GroupLeaderPhaseChanged::OPCODE,
            Self::GroupMemberMatchPenalties(_) => GroupMemberMatchPenalties::OPCODE,
            Self::GroupMentorAreaDialogClosed(_) => GroupMentorAreaDialogClosed::OPCODE,
            Self::GroupCancelMentoring(_) => GroupCancelMentoring::OPCODE,
            Self::GroupAcceptMentoring(_) => GroupAcceptMentoring::OPCODE,
            Self::GroupReferral(_) => GroupReferral::OPCODE,
            Self::GroupRequestResponse(_) => GroupRequestResponse::OPCODE,
            Self::GroupRequestResult(_) => GroupRequestResult::OPCODE,
            Self::GroupSetMemberOrder(_) => GroupSetMemberOrder::OPCODE,
            Self::GroupMaxSizeChanged(_) => GroupMaxSizeChanged::OPCODE,
            Self::GroupSwapMemberOrder(_) => GroupSwapMemberOrder::OPCODE,
            Self::GroupMemberPrimeLevels(_) => GroupMemberPrimeLevels::OPCODE,
            Self::GuildBankItemAdded(_) => GuildBankItemAdded::OPCODE,
            Self::GuildBankItemRemoved(_) => GuildBankItemRemoved::OPCODE,
            Self::GuildBankMoveItem(_) => GuildBankMoveItem::OPCODE,
            Self::GuildBankTransferItem(_) => GuildBankTransferItem::OPCODE,
            Self::GuildBankItemStackUpdate(_) => GuildBankItemStackUpdate::OPCODE,
            Self::GuildBankOpenTab(_) => GuildBankOpenTab::OPCODE,
            Self::GuildBankTabCountUpdate(_) => GuildBankTabCountUpdate::OPCODE,
            Self::GuildBankTabNamesUpdate(_) => GuildBankTabNamesUpdate::OPCODE,
            Self::GuildBankTabSnapshot(_) => GuildBankTabSnapshot::OPCODE,
            Self::GuildClassificationUpdate(_) => GuildClassificationUpdate::OPCODE,
            Self::GuildCreate(_) => GuildCreate::OPCODE,
            Self::GuildEventLogAdded(_) => GuildEventLogAdded::OPCODE,
            Self::GuildEventLogList(_) => GuildEventLogList::OPCODE,
            Self::GuildEventLogRemoved(_) => GuildEventLogRemoved::OPCODE,
            Self::GuildFlagsUpdate(_) => GuildFlagsUpdate::OPCODE,
            Self::GuildCurrencyAndInfluenceUpdate(_) => GuildCurrencyAndInfluenceUpdate::OPCODE,
            Self::GuildInfoMessageUpdate(_) => GuildInfoMessageUpdate::OPCODE,
            Self::GuildInviteRespond(_) => GuildInviteRespond::OPCODE,
            Self::GuildInviteNotify(_) => GuildInviteNotify::OPCODE,
            Self::GuildJoined(_) => GuildJoined::OPCODE,
            Self::GuildLeft(_) => GuildLeft::OPCODE,
            Self::GuildSnapshot(_) => GuildSnapshot::OPCODE,
            Self::GuildRecruitmentAvailabilityUpdate(_) => GuildRecruitmentAvailabilityUpdate::OPCODE,
            Self::GuildRosterBatch(_) => GuildRosterBatch::OPCODE,
            Self::GuildBankWithdrawUpdate(_) => GuildBankWithdrawUpdate::OPCODE,
            Self::GuildMemberRemoved(_) => GuildMemberRemoved::OPCODE,
            Self::GuildMemberUpdated(_) => GuildMemberUpdated::OPCODE,
            Self::GuildMessageOfTheDayUpdate(_) => GuildMessageOfTheDayUpdate::OPCODE,
            Self::GuildModifyStandard(_) => GuildModifyStandard::OPCODE,
            Self::GuildBankTransferMoney(_) => GuildBankTransferMoney::OPCODE,
            Self::GuildNameplateChange(_) => GuildNameplateChange::OPCODE,
            Self::UnitGuildNameplateChanged(_) => UnitGuildNameplateChanged::OPCODE,
            Self::GuildRenamed(_) => GuildRenamed::OPCODE,
            Self::GuildOperation(_) => GuildOperation::OPCODE,
            Self::GuildActivatePerk(_) => GuildActivatePerk::OPCODE,
            Self::GuildRenameBankTab(_) => GuildRenameBankTab::OPCODE,
            Self::GuildPerkActivated(_) => GuildPerkActivated::OPCODE,
            Self::GuildPerkDeactivated(_) => GuildPerkDeactivated::OPCODE,
            Self::GuildPerkUnlocked(_) => GuildPerkUnlocked::OPCODE,
            Self::GuildPvpStatsUpdate(_) => GuildPvpStatsUpdate::OPCODE,
            Self::GuildQueueStateChanged(_) => GuildQueueStateChanged::OPCODE,
            Self::GuildRanksUpdate(_) => GuildRanksUpdate::OPCODE,
            Self::GuildResult(_) => GuildResult::OPCODE,
            Self::GuildBankResult(_) => GuildBankResult::OPCODE,
            Self::GuildSetStandard(_) => GuildSetStandard::OPCODE,
            Self::GuildStandardChanged(_) => GuildStandardChanged::OPCODE,
            Self::UnitGuildMembershipsUpdate(_) => UnitGuildMembershipsUpdate::OPCODE,
            Self::ICCommJoinChannelRequest(_) => ICCommJoinChannelRequest::OPCODE,
            Self::ICCommJoinResult(_) => ICCommJoinResult::OPCODE,
            Self::ICCommChannelJoined(_) => ICCommChannelJoined::OPCODE,
            Self::ICCommLeaveChannel(_) => ICCommLeaveChannel::OPCODE,
            Self::ICCommChannelLeft(_) => ICCommChannelLeft::OPCODE,
            Self::ICCommSendMessage(_) => ICCommSendMessage::OPCODE,
            Self::ICCommSendMessageResult(_) => ICCommSendMessageResult::OPCODE,
            Self::ICCommThrottledNotify(_) => ICCommThrottledNotify::OPCODE,
            Self::ICCommChannelMessage(_) => ICCommChannelMessage::OPCODE,
            Self::InstanceSetBusy(_) => InstanceSetBusy::OPCODE,
            Self::PlaceItemAuctionBid(_) => PlaceItemAuctionBid::OPCODE,
            Self::ItemAuctionBidPosted(_) => ItemAuctionBidPosted::OPCODE,
            Self::ItemAuctionBidResult(_) => ItemAuctionBidResult::OPCODE,
            Self::ItemAuctionExpired(_) => ItemAuctionExpired::OPCODE,
            Self::ItemAuctionOutbid(_) => ItemAuctionOutbid::OPCODE,
            Self::ItemAuctionSearchResults(_) => ItemAuctionSearchResults::OPCODE,
            Self::ItemAuctionWon(_) => ItemAuctionWon::OPCODE,
            Self::ItemAuctionCancelResult(_) => ItemAuctionCancelResult::OPCODE,
            Self::MailItemDeprecationAlert(_) => MailItemDeprecationAlert::OPCODE,
            Self::KeyBindingSetData(_) => KeyBindingSetData::OPCODE,
            Self::SetCurrentInputKeySet(_) => SetCurrentInputKeySet::OPCODE,
            Self::PveLeaderboardData(_) => PveLeaderboardData::OPCODE,
            Self::PvpLeaderboardData(_) => PvpLeaderboardData::OPCODE,
            Self::EldanForgeRequest(_) => EldanForgeRequest::OPCODE,
            Self::MatchingRatedPvpState(_) => MatchingRatedPvpState::OPCODE,
            Self::MatchingEligibilityUpdate(_) => MatchingEligibilityUpdate::OPCODE,
            Self::MatchVoteKickInitiate(_) => MatchVoteKickInitiate::OPCODE,
            Self::MatchVoteSurrenderInitiate(_) => MatchVoteSurrenderInitiate::OPCODE,
            Self::MatchingPenaltyUpdate(_) => MatchingPenaltyUpdate::OPCODE,
            Self::PvpDeathmatchPoolUpdate(_) => PvpDeathmatchPoolUpdate::OPCODE,
            Self::MatchingPvpInactivityAlert(_) => MatchingPvpInactivityAlert::OPCODE,
            Self::PvpKillNotification(_) => PvpKillNotification::OPCODE,
            Self::PvpMatchStateInit(_) => PvpMatchStateInit::OPCODE,
            Self::PvpMatchFinished(_) => PvpMatchFinished::OPCODE,
            Self::PvpMatchStateUpdate(_) => PvpMatchStateUpdate::OPCODE,
            Self::PvpRatingUpdate(_) => PvpRatingUpdate::OPCODE,
            Self::PvpMatchTeamInfo(_) => PvpMatchTeamInfo::OPCODE,
            Self::MatchRoleCheckMemberNotice(_) => MatchRoleCheckMemberNotice::OPCODE,
            Self::MatchQueueDebugDump(_) => MatchQueueDebugDump::OPCODE,
            Self::MatchVoteKickCanceled(_) => MatchVoteKickCanceled::OPCODE,
            Self::MatchVoteKickFailed(_) => MatchVoteKickFailed::OPCODE,
            Self::MatchVoteKickBegin(_) => MatchVoteKickBegin::OPCODE,
            Self::MatchVoteKickResult(_) => MatchVoteKickResult::OPCODE,
            Self::MatchCastVoteKick(_) => MatchCastVoteKick::OPCODE,
            Self::MatchVoteKickSucceeded(_) => MatchVoteKickSucceeded::OPCODE,
            Self::MatchVoteSurrenderEnd(_) => MatchVoteSurrenderEnd::OPCODE,
            Self::MatchVoteSurrenderBegin(_) => MatchVoteSurrenderBegin::OPCODE,
            Self::MatchVoteSurrenderResult(_) => MatchVoteSurrenderResult::OPCODE,
            Self::MatchCastVoteSurrender(_) => MatchCastVoteSurrender::OPCODE,
            Self::MatchingAverageWaitTimeUpdate(_) => MatchingAverageWaitTimeUpdate::OPCODE,
            Self::OwnedCommodityOrders(_) => OwnedCommodityOrders::OPCODE,
            Self::OwnedItemAuctions(_) => OwnedItemAuctions::OPCODE,
            Self::PetCustomizationFailed(_) => PetCustomizationFailed::OPCODE,
            Self::ReportPlayerSpamOrAbuse(_) => ReportPlayerSpamOrAbuse::OPCODE,
            Self::SubmitSupportTicket(_) => SubmitSupportTicket::OPCODE,
            Self::PostCommodityOrder(_) => PostCommodityOrder::OPCODE,
            Self::PostCommodityOrderResult(_) => PostCommodityOrderResult::OPCODE,
            Self::PostItemAuction(_) => PostItemAuction::OPCODE,
            Self::PostItemAuctionResult(_) => PostItemAuctionResult::OPCODE,
            Self::PrimalMatrixStateUpdate(_) => PrimalMatrixStateUpdate::OPCODE,
            Self::InitiatePTRCharacterCopyInWorld(_) => InitiatePTRCharacterCopyInWorld::OPCODE,
            Self::PublicEventBombDropped(_) => PublicEventBombDropped::OPCODE,
            Self::PublicEventBombStatus(_) => PublicEventBombStatus::OPCODE,
            Self::PublicEventObjectiveStartNotify(_) => PublicEventObjectiveStartNotify::OPCODE,
            Self::PublicEventRequestScoreboard(_) => PublicEventRequestScoreboard::OPCODE,
            Self::ActivePublicEventState(_) => ActivePublicEventState::OPCODE,
            Self::RaidInfoRequest(_) => RaidInfoRequest::OPCODE,
            Self::RaidInfoResponse(_) => RaidInfoResponse::OPCODE,
            Self::GenericMapNodeState(_) => GenericMapNodeState::OPCODE,
            Self::GenericMapNodeSelect(_) => GenericMapNodeSelect::OPCODE,
            Self::GenericMapShow(_) => GenericMapShow::OPCODE,
            Self::StoryPanelDialogHide(_) => StoryPanelDialogHide::OPCODE,
            Self::RealmFirstAchievementAnnounce(_) => RealmFirstAchievementAnnounce::OPCODE,
            Self::RealmMessages(_) => RealmMessages::OPCODE,
            Self::RedeemCREDD(_) => RedeemCREDD::OPCODE,
            Self::VisualEffectsEnd(_) => VisualEffectsEnd::OPCODE,
            Self::VisualEffectEnd(_) => VisualEffectEnd::OPCODE,
            Self::UnitVisualEffectsEnd(_) => UnitVisualEffectsEnd::OPCODE,
            Self::RenameCommunity(_) => RenameCommunity::OPCODE,
            Self::PvpLeaderboardRequest(_) => PvpLeaderboardRequest::OPCODE,
            Self::PveLeaderboardRequest(_) => PveLeaderboardRequest::OPCODE,
            Self::PlayerLevelUpBroadcastRequest(_) => PlayerLevelUpBroadcastRequest::OPCODE,
            Self::ReturnPendingGift(_) => ReturnPendingGift::OPCODE,
            Self::RewardRotationGrantRemove(_) => RewardRotationGrantRemove::OPCODE,
            Self::RewardRotationGrantsSnapshot(_) => RewardRotationGrantsSnapshot::OPCODE,
            Self::RewardRotationGrantUpdate(_) => RewardRotationGrantUpdate::OPCODE,
            Self::RewardRotationsUpdate(_) => RewardRotationsUpdate::OPCODE,
            Self::RewardRotationGrantAdd(_) => RewardRotationGrantAdd::OPCODE,
            Self::RequestRewardRotationUpdate(_) => RequestRewardRotationUpdate::OPCODE,
            Self::RequestItemAuctions(_) => RequestItemAuctions::OPCODE,
            Self::DestinationArrowUpdate(_) => DestinationArrowUpdate::OPCODE,
            Self::SpellInteractionResult(_) => SpellInteractionResult::OPCODE,
            Self::SplineCreate(_) => SplineCreate::OPCODE,
            Self::SplineCloneOffset(_) => SplineCloneOffset::OPCODE,
            Self::SplineDestroy(_) => SplineDestroy::OPCODE,
            Self::SplineKeepAliveQuery(_) => SplineKeepAliveQuery::OPCODE,
            Self::SteamAuthSessionTicket(_) => SteamAuthSessionTicket::OPCODE,
            Self::StorefrontCompleteOrderVirtualCurrencyPackage(_) => StorefrontCompleteOrderVirtualCurrencyPackage::OPCODE,
            Self::StorefrontPurchaseVirtualCurrencyPackage(_) => StorefrontPurchaseVirtualCurrencyPackage::OPCODE,
            Self::SummonVanityPet(_) => SummonVanityPet::OPCODE,
            Self::SubmitSuggestion(_) => SubmitSuggestion::OPCODE,
            Self::WorldSessionResetTrigger(_) => WorldSessionResetTrigger::OPCODE,
            Self::MapTrackedUnitDisable(_) => MapTrackedUnitDisable::OPCODE,
            Self::MapTrackedUnitUpdate(_) => MapTrackedUnitUpdate::OPCODE,
            Self::UnitTetherAnchor(_) => UnitTetherAnchor::OPCODE,
            Self::PlayerModifierRemove(_) => PlayerModifierRemove::OPCODE,
            Self::UnitMiniMapMarkerChanged(_) => UnitMiniMapMarkerChanged::OPCODE,
            Self::LootItemLootable(_) => LootItemLootable::OPCODE,
            Self::UnitVisibility(_) => UnitVisibility::OPCODE,
            Self::PublicEventUnitSnapshot(_) => PublicEventUnitSnapshot::OPCODE,
            Self::PublicEventUnitDelta(_) => PublicEventUnitDelta::OPCODE,
            Self::UnitPvpFlagsUpdate(_) => UnitPvpFlagsUpdate::OPCODE,
            Self::UnitLinkTargetUpdate(_) => UnitLinkTargetUpdate::OPCODE,
            Self::PlayerModifierSet(_) => PlayerModifierSet::OPCODE,
            Self::CharacterEntitlementUpdate(_) => CharacterEntitlementUpdate::OPCODE,
            Self::UnitExperienceGainList(_) => UnitExperienceGainList::OPCODE,
            Self::UnitIdListUpdate(_) => UnitIdListUpdate::OPCODE,
            Self::UnitGroupChanged(_) => UnitGroupChanged::OPCODE,
            Self::UnitAuxiliaryValueUpdate(_) => UnitAuxiliaryValueUpdate::OPCODE,
            Self::UnitTaggerUpdate(_) => UnitTaggerUpdate::OPCODE,
            Self::UnitHealthCeiling(_) => UnitHealthCeiling::OPCODE,
            Self::UnitHealthFloor(_) => UnitHealthFloor::OPCODE,
            Self::SpellCastWithServiceToken(_) => SpellCastWithServiceToken::OPCODE,
            Self::WarPartyBossTokensUpdate(_) => WarPartyBossTokensUpdate::OPCODE,
            Self::WarPartyMatchResults(_) => WarPartyMatchResults::OPCODE,
            Self::WarPartyListBossTokensRequest(_) => WarPartyListBossTokensRequest::OPCODE,
            Self::WarplotBattleStateUpdate(_) => WarplotBattleStateUpdate::OPCODE,
            Self::WhoRequest(_) => WhoRequest::OPCODE,
            Self::WhoResponse(_) => WhoResponse::OPCODE,
            Self::ZoneMapUpdateHexGroup(_) => ZoneMapUpdateHexGroup::OPCODE,
            Self::AccountEntitlements(_) => AccountEntitlements::OPCODE,
            Self::AccountItemCooldowns(_) => AccountItemCooldowns::OPCODE,
            Self::AccountWeeklyOmnibits(_) => AccountWeeklyOmnibits::OPCODE,
            Self::AccountPrivilegeRestrictionUpdate(_) => AccountPrivilegeRestrictionUpdate::OPCODE,
            Self::AccountSupportTicketResult(_) => AccountSupportTicketResult::OPCODE,
            Self::AccountItemCooldownUpdate(_) => AccountItemCooldownUpdate::OPCODE,
            Self::AccountPendingItemRemove(_) => AccountPendingItemRemove::OPCODE,
            Self::AccountWalletUpdate(_) => AccountWalletUpdate::OPCODE,
            Self::CharacterGenericUnlockList(_) => CharacterGenericUnlockList::OPCODE,
            Self::CharacterGenericUnlockAdded(_) => CharacterGenericUnlockAdded::OPCODE,
            Self::AccountGenericUnlockAdded(_) => AccountGenericUnlockAdded::OPCODE,
            Self::AccountGenericUnlockSnapshot(_) => AccountGenericUnlockSnapshot::OPCODE,
            Self::GenericUnlockResult(_) => GenericUnlockResult::OPCODE,
            Self::StoreError(_) => StoreError::OPCODE,
            Self::StoreCompleteOrderVirtualCurrencyPackageResult(_) => StoreCompleteOrderVirtualCurrencyPackageResult::OPCODE,
            Self::StorePurchaseVirtualCurrencyPackageResult(_) => StorePurchaseVirtualCurrencyPackageResult::OPCODE,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Ping(_) => Ping::NAME,
            Self::Pong(_) => Pong::NAME,
            Self::NoOp(_) => NoOp::NAME,
            Self::ServerHello(_) => ServerHello::NAME,
            Self::MaxCharacterLevelAchieved(_) => MaxCharacterLevelAchieved::NAME,
            Self::WorldEntered(_) => WorldEntered::NAME,
            Self::PetSpawned(_) => PetSpawned::NAME,
            Self::ActionBarPetCommand(_) => ActionBarPetCommand::NAME,
            Self::InboundPregameEnvelope(_) => InboundPregameEnvelope::NAME,
            Self::ItemTraders(_) => ItemTraders::NAME,
            Self::LogoutUpdate(_) => LogoutUpdate::NAME,
            Self::CastIndexedAction(_) => CastIndexedAction::NAME,
            Self::ActivateTarget(_) => ActivateTarget::NAME,
            Self::ActivateUnit(_) => ActivateUnit::NAME,
            Self::CastTableSpell(_) => CastTableSpell::NAME,
            Self::CastAbilitySlot(_) => CastAbilitySlot::NAME,
            Self::CastAbilitySlotAtPosition(_) => CastAbilitySlotAtPosition::NAME,
            Self::CastSpell(_) => CastSpell::NAME,
            Self::WorldEntryPrepare(_) => WorldEntryPrepare::NAME,
            Self::AchievementList(_) => AchievementList::NAME,
            Self::AchievementUpdate(_) => AchievementUpdate::NAME,
            Self::ItemCreatedFloater(_) => ItemCreatedFloater::NAME,
            Self::RequestActionSetChanges(_) => RequestActionSetChanges::NAME,
            Self::ActionSetCacheClear(_) => ActionSetCacheClear::NAME,
            Self::ActivateUnitNoSpell(_) => ActivateUnitNoSpell::NAME,
            Self::BankQuickMoveRequest(_) => BankQuickMoveRequest::NAME,
            Self::FriendshipSetLock(_) => FriendshipSetLock::NAME,
            Self::BuybackItemAdded(_) => BuybackItemAdded::NAME,
            Self::VendorBuyback(_) => VendorBuyback::NAME,
            Self::BuybackItemList(_) => BuybackItemList::NAME,
            Self::BuybackItemRemoved(_) => BuybackItemRemoved::NAME,
            Self::VendorBuy(_) => VendorBuy::NAME,
            Self::LogoutRequest(_) => LogoutRequest::NAME,
            Self::LogoutConfirm(_) => LogoutConfirm::NAME,
            Self::DuelCancelWarning(_) => DuelCancelWarning::NAME,
            Self::StunBreakoutInput(_) => StunBreakoutInput::NAME,
            Self::StunBreakoutDirection(_) => StunBreakoutDirection::NAME,
            Self::ChallengeActionRequest(_) => ChallengeActionRequest::NAME,
            Self::ChallengeEventNotify(_) => ChallengeEventNotify::NAME,
            Self::ChallengeStateList(_) => ChallengeStateList::NAME,
            Self::SetResidencePrivacy(_) => SetResidencePrivacy::NAME,
            Self::CloseInstanceSettings(_) => CloseInstanceSettings::NAME,
            Self::ClientOptionFlags(_) => ClientOptionFlags::NAME,
            Self::PublicEventEnd(_) => PublicEventEnd::NAME,
            Self::ConvertResource(_) => ConvertResource::NAME,
            Self::CostumeUpdate(_) => CostumeUpdate::NAME,
            Self::CostumeList(_) => CostumeList::NAME,
            Self::CharacterCreateResult(_) => CharacterCreateResult::NAME,
            Self::LootCurrencyNotice(_) => LootCurrencyNotice::NAME,
            Self::Dash(_) => Dash::NAME,
            Self::ZoneCompletionSnapshot(_) => ZoneCompletionSnapshot::NAME,
            Self::ZoneCompletionUpdate(_) => ZoneCompletionUpdate::NAME,
            Self::ZoneCompletionJournalUpdate(_) => ZoneCompletionJournalUpdate::NAME,
            Self::HeldKeyReport(_) => HeldKeyReport::NAME,
            Self::TargetPlayerResurrectCast(_) => TargetPlayerResurrectCast::NAME,
            Self::CharacterDeleteResult(_) => CharacterDeleteResult::NAME,
            Self::CharacterDisabled(_) => CharacterDisabled::NAME,
            Self::DuelAccept(_) => DuelAccept::NAME,
            Self::DuelDecline(_) => DuelDecline::NAME,
            Self::DuelForfeit(_) => DuelForfeit::NAME,
            Self::DuelErrorNotify(_) => DuelErrorNotify::NAME,
            Self::DuelInitiate(_) => DuelInitiate::NAME,
            Self::ScanBotDismiss(_) => ScanBotDismiss::NAME,
            Self::WorldSettings(_) => WorldSettings::NAME,
            Self::WorldLoaded(_) => WorldLoaded::NAME,
            Self::PathNodeActivate(_) => PathNodeActivate::NAME,
            Self::PowerMapCollected(_) => PowerMapCollected::NAME,
            Self::PowerMapStarted(_) => PowerMapStarted::NAME,
            Self::PowerMapEntered(_) => PowerMapEntered::NAME,
            Self::PowerMapExited(_) => PowerMapExited::NAME,
            Self::PowerMapFailed(_) => PowerMapFailed::NAME,
            Self::PowerMapStartRequest(_) => PowerMapStartRequest::NAME,
            Self::PowerMapWaiting(_) => PowerMapWaiting::NAME,
            Self::FallReport(_) => FallReport::NAME,
            Self::BelowWorldReport(_) => BelowWorldReport::NAME,
            Self::CharacterFlagsUpdate(_) => CharacterFlagsUpdate::NAME,
            Self::TaxiTravel(_) => TaxiTravel::NAME,
            Self::GenericError(_) => GenericError::NAME,
            Self::HazardNotify(_) => HazardNotify::NAME,
            Self::HazardStateUpdate(_) => HazardStateUpdate::NAME,
            Self::HazardRegionMarkersUpdate(_) => HazardRegionMarkersUpdate::NAME,
            Self::HousingIdentifiers(_) => HousingIdentifiers::NAME,
            Self::GenericErrorForUnit(_) => GenericErrorForUnit::NAME,
            Self::ItemAdd(_) => ItemAdd::NAME,
            Self::PublicEventJoin(_) => PublicEventJoin::NAME,
            Self::PublicEventLeave(_) => PublicEventLeave::NAME,
            Self::DuelLeftArea(_) => DuelLeftArea::NAME,
            Self::CreateOptionList(_) => CreateOptionList::NAME,
            Self::CharacterList(_) => CharacterList::NAME,
            Self::LootBindCheck(_) => LootBindCheck::NAME,
            Self::MailDelete(_) => MailDelete::NAME,
            Self::MailMarkRead(_) => MailMarkRead::NAME,
            Self::MailPayCod(_) => MailPayCod::NAME,
            Self::MailReturn(_) => MailReturn::NAME,
            Self::MailTakeAll(_) => MailTakeAll::NAME,
            Self::MailTakeAttachment(_) => MailTakeAttachment::NAME,
            Self::MailTakeMoney(_) => MailTakeMoney::NAME,
            Self::MountUnlocked(_) => MountUnlocked::NAME,
            Self::ItemToSupplySatchel(_) => ItemToSupplySatchel::NAME,
            Self::PetCustomizationSnapshot(_) => PetCustomizationSnapshot::NAME,
            Self::PetCustomizationUpdate(_) => PetCustomizationUpdate::NAME,
            Self::PublicEventObjectiveSnapshot(_) => PublicEventObjectiveSnapshot::NAME,
            Self::PublicEventObjectiveStateUpdate(_) => PublicEventObjectiveStateUpdate::NAME,
            Self::PublicEventAuxValueUpdate(_) => PublicEventAuxValueUpdate::NAME,
            Self::PublicEventTimerUpdate(_) => PublicEventTimerUpdate::NAME,
            Self::PublicEventSelfStatsUpdate(_) => PublicEventSelfStatsUpdate::NAME,
            Self::PublicEventSingleStatUpdate(_) => PublicEventSingleStatUpdate::NAME,
            Self::RealmTransfer(_) => RealmTransfer::NAME,
            Self::ItemRemove(_) => ItemRemove::NAME,
            Self::ItemDeleteRequest(_) => ItemDeleteRequest::NAME,
            Self::AbilityItemRemove(_) => AbilityItemRemove::NAME,
            Self::CharacterRenameResult(_) => CharacterRenameResult::NAME,
            Self::VendorRepair(_) => VendorRepair::NAME,
            Self::CorpseLootInteractRequest(_) => CorpseLootInteractRequest::NAME,
            Self::LootRequest(_) => LootRequest::NAME,
            Self::RespecAmps(_) => RespecAmps::NAME,
            Self::AmpRespecResult(_) => AmpRespecResult::NAME,
            Self::InstanceResetError(_) => InstanceResetError::NAME,
            Self::InstanceResetSingleResult(_) => InstanceResetSingleResult::NAME,
            Self::ResurrectRequest(_) => ResurrectRequest::NAME,
            Self::CasterResurrectedPlayer(_) => CasterResurrectedPlayer::NAME,
            Self::KnockdownBreak(_) => KnockdownBreak::NAME,
            Self::LootRollChoice(_) => LootRollChoice::NAME,
            Self::ItemSalvageRequest(_) => ItemSalvageRequest::NAME,
            Self::ScanBotAction(_) => ScanBotAction::NAME,
            Self::CharacterSelectFail(_) => CharacterSelectFail::NAME,
            Self::SelectInstanceSettings(_) => SelectInstanceSettings::NAME,
            Self::InstanceSettingsDialog(_) => InstanceSettingsDialog::NAME,
            Self::VendorSell(_) => VendorSell::NAME,
            Self::VendorSellJunk(_) => VendorSellJunk::NAME,
            Self::MailSend(_) => MailSend::NAME,
            Self::AbilityPoints(_) => AbilityPoints::NAME,
            Self::ActionBarShortcutSet(_) => ActionBarShortcutSet::NAME,
            Self::ActionBarShortcutDynamic(_) => ActionBarShortcutDynamic::NAME,
            Self::ActionBarShortcutBar(_) => ActionBarShortcutBar::NAME,
            Self::BindPointSet(_) => BindPointSet::NAME,
            Self::SetIgnoreDuelRequests(_) => SetIgnoreDuelRequests::NAME,
            Self::SetSpec(_) => SetSpec::NAME,
            Self::SpecChanged(_) => SpecChanged::NAME,
            Self::ContextSpellShortcut(_) => ContextSpellShortcut::NAME,
            Self::SetWeaponSheathed(_) => SetWeaponSheathed::NAME,
            Self::TutorialPopup(_) => TutorialPopup::NAME,
            Self::AbilityUpdate(_) => AbilityUpdate::NAME,
            Self::ItemSplitRequest(_) => ItemSplitRequest::NAME,
            Self::ItemStackCount(_) => ItemStackCount::NAME,
            Self::ScanBotSummon(_) => ScanBotSummon::NAME,
            Self::ItemMoveRequest(_) => ItemMoveRequest::NAME,
            Self::ItemFromSupplySatchel(_) => ItemFromSupplySatchel::NAME,
            Self::TargetUnitChanged(_) => TargetUnitChanged::NAME,
            Self::TaxiNodeUnlocked(_) => TaxiNodeUnlocked::NAME,
            Self::TaxiNodesCleared(_) => TaxiNodesCleared::NAME,
            Self::TaxiNodeList(_) => TaxiNodeList::NAME,
            Self::UnitTitleUpdate(_) => UnitTitleUpdate::NAME,
            Self::CharacterTitleChange(_) => CharacterTitleChange::NAME,
            Self::CharacterTitleList(_) => CharacterTitleList::NAME,
            Self::P2PTradeAcceptInvite(_) => P2PTradeAcceptInvite::NAME,
            Self::P2PTradeAddItem(_) => P2PTradeAddItem::NAME,
            Self::P2PTradeItemAdded(_) => P2PTradeItemAdded::NAME,
            Self::P2PTradeCancel(_) => P2PTradeCancel::NAME,
            Self::P2PTradeCommitToggle(_) => P2PTradeCommitToggle::NAME,
            Self::P2PTradeDeclineInvite(_) => P2PTradeDeclineInvite::NAME,
            Self::P2PTradeInitiate(_) => P2PTradeInitiate::NAME,
            Self::P2PTradeInvite(_) => P2PTradeInvite::NAME,
            Self::P2PTradeRemoveItem(_) => P2PTradeRemoveItem::NAME,
            Self::P2PTradeItemRemoved(_) => P2PTradeItemRemoved::NAME,
            Self::P2PTradeResult(_) => P2PTradeResult::NAME,
            Self::P2PTradeSetMoney(_) => P2PTradeSetMoney::NAME,
            Self::P2PTradeMoneyChange(_) => P2PTradeMoneyChange::NAME,
            Self::SupplySatchelCount(_) => SupplySatchelCount::NAME,
            Self::AssignLocalPlayer(_) => AssignLocalPlayer::NAME,
            Self::ActionSet(_) => ActionSet::NAME,
            Self::StanceChanged(_) => StanceChanged::NAME,
            Self::AbilityBook(_) => AbilityBook::NAME,
            Self::AmpPowerUpdate(_) => AmpPowerUpdate::NAME,
            Self::CommitAmpSpec(_) => CommitAmpSpec::NAME,
            Self::AmpList(_) => AmpList::NAME,
            Self::ReputationChange(_) => ReputationChange::NAME,
            Self::ItemDurability(_) => ItemDurability::NAME,
            Self::PathXp(_) => PathXp::NAME,
            Self::ResurrectOptions(_) => ResurrectOptions::NAME,
            Self::ExperienceGained(_) => ExperienceGained::NAME,
            Self::LootVacuumRequest(_) => LootVacuumRequest::NAME,
            Self::DismountRequest(_) => DismountRequest::NAME,
            Self::VehicleBoardRequest(_) => VehicleBoardRequest::NAME,
            Self::PlayerControlState(_) => PlayerControlState::NAME,
            Self::MapZoneExploreBitmap(_) => MapZoneExploreBitmap::NAME,
            Self::ChatChannelAction(_) => ChatChannelAction::NAME,
            Self::ChatChannelMemberFlags(_) => ChatChannelMemberFlags::NAME,
            Self::ChatChannelJoinResult(_) => ChatChannelJoinResult::NAME,
            Self::ChatChannelJoined(_) => ChatChannelJoined::NAME,
            Self::ChatChannelLeft(_) => ChatChannelLeft::NAME,
            Self::ChatChannelMemberList(_) => ChatChannelMemberList::NAME,
            Self::ChatMessageAccepted(_) => ChatMessageAccepted::NAME,
            Self::ChatSend(_) => ChatSend::NAME,
            Self::ChatSystemTextId(_) => ChatSystemTextId::NAME,
            Self::ChatMessage(_) => ChatMessage::NAME,
            Self::ChatSystemText(_) => ChatSystemText::NAME,
            Self::ChatResult(_) => ChatResult::NAME,
            Self::ChatWhisperSend(_) => ChatWhisperSend::NAME,
            Self::ChatWhisperFailed(_) => ChatWhisperFailed::NAME,
            Self::ChatZoneChanged(_) => ChatZoneChanged::NAME,
            Self::CinematicStart(_) => CinematicStart::NAME,
            Self::CinematicActorAttach(_) => CinematicActorAttach::NAME,
            Self::CinematicAudioListener(_) => CinematicAudioListener::NAME,
            Self::CinematicCameraAttach(_) => CinematicCameraAttach::NAME,
            Self::CinematicCameraVector(_) => CinematicCameraVector::NAME,
            Self::CinematicCameraSpline(_) => CinematicCameraSpline::NAME,
            Self::CinematicCameraTransition(_) => CinematicCameraTransition::NAME,
            Self::CinematicCameraUnit(_) => CinematicCameraUnit::NAME,
            Self::CinematicCamera(_) => CinematicCamera::NAME,
            Self::CinematicWorldInput(_) => CinematicWorldInput::NAME,
            Self::CinematicFullScreenEffect(_) => CinematicFullScreenEffect::NAME,
            Self::CinematicClientMissile(_) => CinematicClientMissile::NAME,
            Self::CinematicVisualEffect(_) => CinematicVisualEffect::NAME,
            Self::CinematicActorDestroy(_) => CinematicActorDestroy::NAME,
            Self::CinematicActorDetach(_) => CinematicActorDetach::NAME,
            Self::CinematicExitRelease(_) => CinematicExitRelease::NAME,
            Self::CinematicActorVisibility(_) => CinematicActorVisibility::NAME,
            Self::CinematicGameCameraAngles(_) => CinematicGameCameraAngles::NAME,
            Self::CinematicHold(_) => CinematicHold::NAME,
            Self::CinematicFullScreenEffectEnd(_) => CinematicFullScreenEffectEnd::NAME,
            Self::CinematicClientMissileEnd(_) => CinematicClientMissileEnd::NAME,
            Self::CinematicVisualEffectEnd(_) => CinematicVisualEffectEnd::NAME,
            Self::CinematicTimelineOffset(_) => CinematicTimelineOffset::NAME,
            Self::CinematicScene(_) => CinematicScene::NAME,
            Self::CinematicActor(_) => CinematicActor::NAME,
            Self::CinematicStoryPanelHide(_) => CinematicStoryPanelHide::NAME,
            Self::CinematicText(_) => CinematicText::NAME,
            Self::CinematicAmbientEffects(_) => CinematicAmbientEffects::NAME,
            Self::CinematicImmediateAngles(_) => CinematicImmediateAngles::NAME,
            Self::CinematicEndNow(_) => CinematicEndNow::NAME,
            Self::CinematicLetterbox(_) => CinematicLetterbox::NAME,
            Self::CinematicActorSpline(_) => CinematicActorSpline::NAME,
            Self::CinematicActorAngle(_) => CinematicActorAngle::NAME,
            Self::CinematicActorMode(_) => CinematicActorMode::NAME,
            Self::CinematicBegin(_) => CinematicBegin::NAME,
            Self::ClaimPendingItemGroup(_) => ClaimPendingItemGroup::NAME,
            Self::InteractionClose(_) => InteractionClose::NAME,
            Self::PregameKeepAlive(_) => PregameKeepAlive::NAME,
            Self::EncryptedEnvelope(_) => EncryptedEnvelope::NAME,
            Self::CombatLog(_) => CombatLog::NAME,
            Self::CostumeSaveRequest(_) => CostumeSaveRequest::NAME,
            Self::SetActiveCostumeIndex(_) => SetActiveCostumeIndex::NAME,
            Self::CostumeSaveResult(_) => CostumeSaveResult::NAME,
            Self::CostumeItemUnlockSingleResult(_) => CostumeItemUnlockSingleResult::NAME,
            Self::CostumeUnlockedItemsSnapshot(_) => CostumeUnlockedItemsSnapshot::NAME,
            Self::CharacterCreate(_) => CharacterCreate::NAME,
            Self::PlainEnvelope(_) => PlainEnvelope::NAME,
            Self::CharacterInitialize(_) => CharacterInitialize::NAME,
            Self::RegisterWorldUnit(_) => RegisterWorldUnit::NAME,
            Self::AccountStatus(_) => AccountStatus::NAME,
            Self::CharacterDelete(_) => CharacterDelete::NAME,
            Self::UnitDestroy(_) => UnitDestroy::NAME,
            Self::DialogOpened(_) => DialogOpened::NAME,
            Self::DialogStart(_) => DialogStart::NAME,
            Self::DialogEnd(_) => DialogEnd::NAME,
            Self::ServerLuaEvent(_) => ServerLuaEvent::NAME,
            Self::QuestAbandon(_) => QuestAbandon::NAME,
            Self::QuestAccept(_) => QuestAccept::NAME,
            Self::QuestState(_) => QuestState::NAME,
            Self::QuestComplete(_) => QuestComplete::NAME,
            Self::QuestIgnore(_) => QuestIgnore::NAME,
            Self::QuestInit(_) => QuestInit::NAME,
            Self::QuestMentioned(_) => QuestMentioned::NAME,
            Self::QuestObjectiveProgress(_) => QuestObjectiveProgress::NAME,
            Self::QuestPeriodicReset(_) => QuestPeriodicReset::NAME,
            Self::QuestShareOffer(_) => QuestShareOffer::NAME,
            Self::QuestTrack(_) => QuestTrack::NAME,
            Self::QuestRetry(_) => QuestRetry::NAME,
            Self::EnterWorldHandoff(_) => EnterWorldHandoff::NAME,
            Self::Emote(_) => Emote::NAME,
            Self::UnitEmote(_) => UnitEmote::NAME,
            Self::CostumeForgetUnlockedItem(_) => CostumeForgetUnlockedItem::NAME,
            Self::WorldEnvelope(_) => WorldEnvelope::NAME,
            Self::FriendshipAddByIdentity(_) => FriendshipAddByIdentity::NAME,
            Self::FriendshipAddByName(_) => FriendshipAddByName::NAME,
            Self::FriendshipAdded(_) => FriendshipAdded::NAME,
            Self::FriendshipInvitesSnapshot(_) => FriendshipInvitesSnapshot::NAME,
            Self::FriendshipInviteRemoved(_) => FriendshipInviteRemoved::NAME,
            Self::FriendshipInviteRespond(_) => FriendshipInviteRespond::NAME,
            Self::FriendshipInvitesMarkSeen(_) => FriendshipInvitesMarkSeen::NAME,
            Self::FriendshipSnapshot(_) => FriendshipSnapshot::NAME,
            Self::FriendshipRemoveByIdentity(_) => FriendshipRemoveByIdentity::NAME,
            Self::FriendshipRemoveByName(_) => FriendshipRemoveByName::NAME,
            Self::FriendshipRemoved(_) => FriendshipRemoved::NAME,
            Self::FriendshipResult(_) => FriendshipResult::NAME,
            Self::FriendshipOnlineStatusUpdate(_) => FriendshipOnlineStatusUpdate::NAME,
            Self::FortunesFlipCardRequest(_) => FortunesFlipCardRequest::NAME,
            Self::FortunesCardFlipUpdate(_) => FortunesCardFlipUpdate::NAME,
            Self::FortunesErrorOrStatus(_) => FortunesErrorOrStatus::NAME,
            Self::FortunesSessionAndDrawResult(_) => FortunesSessionAndDrawResult::NAME,
            Self::FortunesLootPoolSnapshot(_) => FortunesLootPoolSnapshot::NAME,
            Self::FortunesOpenSessionRequest(_) => FortunesOpenSessionRequest::NAME,
            Self::FortunesSpendCoinRequest(_) => FortunesSpendCoinRequest::NAME,
            Self::RealmRedirect(_) => RealmRedirect::NAME,
            Self::InboundWorldEnvelope(_) => InboundWorldEnvelope::NAME,
            Self::RealmBroadcast(_) => RealmBroadcast::NAME,
            Self::LoginBlob(_) => LoginBlob::NAME,
            Self::GroupMemberAdded(_) => GroupMemberAdded::NAME,
            Self::GroupSetFlags(_) => GroupSetFlags::NAME,
            Self::GroupSetMemberFlags(_) => GroupSetMemberFlags::NAME,
            Self::GroupFlagsChanged(_) => GroupFlagsChanged::NAME,
            Self::GroupSetInstanceDifficulty(_) => GroupSetInstanceDifficulty::NAME,
            Self::GroupInvite(_) => GroupInvite::NAME,
            Self::GroupInviteResponse(_) => GroupInviteResponse::NAME,
            Self::GroupInviteResult(_) => GroupInviteResult::NAME,
            Self::GroupInvited(_) => GroupInvited::NAME,
            Self::GroupJoined(_) => GroupJoined::NAME,
            Self::GroupKick(_) => GroupKick::NAME,
            Self::GroupLeave(_) => GroupLeave::NAME,
            Self::GroupLeft(_) => GroupLeft::NAME,
            Self::GroupSetLootRules(_) => GroupSetLootRules::NAME,
            Self::GroupLootRulesChanged(_) => GroupLootRulesChanged::NAME,
            Self::GroupSetTargetMarker(_) => GroupSetTargetMarker::NAME,
            Self::GroupMemberFlagsChanged(_) => GroupMemberFlagsChanged::NAME,
            Self::GroupActionResult(_) => GroupActionResult::NAME,
            Self::GroupPromote(_) => GroupPromote::NAME,
            Self::GroupLeaderChanged(_) => GroupLeaderChanged::NAME,
            Self::GroupReadyCheckStart(_) => GroupReadyCheckStart::NAME,
            Self::GroupReadyCheckStarted(_) => GroupReadyCheckStarted::NAME,
            Self::GroupMemberRemoved(_) => GroupMemberRemoved::NAME,
            Self::GroupTargetMarkerSet(_) => GroupTargetMarkerSet::NAME,
            Self::QuestShareResponse(_) => QuestShareResponse::NAME,
            Self::QuestShare(_) => QuestShare::NAME,
            Self::QuestShareResult(_) => QuestShareResult::NAME,
            Self::GroupMemberStats(_) => GroupMemberStats::NAME,
            Self::GroupMemberPlace(_) => GroupMemberPlace::NAME,
            Self::GroupMemberPositions(_) => GroupMemberPositions::NAME,
            Self::AbilityButton(_) => AbilityButton::NAME,
            Self::HousingPlacedResidences(_) => HousingPlacedResidences::NAME,
            Self::HousingDecorRecords(_) => HousingDecorRecords::NAME,
            Self::HousingResidenceRecords(_) => HousingResidenceRecords::NAME,
            Self::HousingPlotRecords(_) => HousingPlotRecords::NAME,
            Self::HousingDecorPropTransform(_) => HousingDecorPropTransform::NAME,
            Self::DepositDecorItem(_) => DepositDecorItem::NAME,
            Self::RequestCommunityRemoveResidence(_) => RequestCommunityRemoveResidence::NAME,
            Self::CrateAllDecor(_) => CrateAllDecor::NAME,
            Self::HousingUnsent04ED(_) => HousingUnsent04ED::NAME,
            Self::DonateDecorToCommunity(_) => DonateDecorToCommunity::NAME,
            Self::HousingHarvestItemsSent(_) => HousingHarvestItemsSent::NAME,
            Self::HousingNeighborhoodName(_) => HousingNeighborhoodName::NAME,
            Self::HousingUnsent0504(_) => HousingUnsent0504::NAME,
            Self::HousingNeighborhoodRecords(_) => HousingNeighborhoodRecords::NAME,
            Self::HousingNeighborRecords(_) => HousingNeighborRecords::NAME,
            Self::HousingPlugCatalog(_) => HousingPlugCatalog::NAME,
            Self::ModifyResidenceDecor(_) => ModifyResidenceDecor::NAME,
            Self::UpdateHousingDecor(_) => UpdateHousingDecor::NAME,
            Self::UpdateInteriorWallpaper(_) => UpdateInteriorWallpaper::NAME,
            Self::SetResidenceOptions(_) => SetResidenceOptions::NAME,
            Self::UpdateHousingPlug(_) => UpdateHousingPlug::NAME,
            Self::InviteHousingNeighbor(_) => InviteHousingNeighbor::NAME,
            Self::AnswerNeighborInvite(_) => AnswerNeighborInvite::NAME,
            Self::HousingNeighborInvite(_) => HousingNeighborInvite::NAME,
            Self::EvictHousingNeighbor(_) => EvictHousingNeighbor::NAME,
            Self::HousingNeighborEntry0516(_) => HousingNeighborEntry0516::NAME,
            Self::SetNeighborPermission(_) => SetNeighborPermission::NAME,
            Self::HousingNeighborUpdate(_) => HousingNeighborUpdate::NAME,
            Self::HousingPlotDecorCrated(_) => HousingPlotDecorCrated::NAME,
            Self::HousingUnsent0522(_) => HousingUnsent0522::NAME,
            Self::HousingUnsent0523(_) => HousingUnsent0523::NAME,
            Self::RequestPlugCatalog(_) => RequestPlugCatalog::NAME,
            Self::HousingCommunitySearchRecords(_) => HousingCommunitySearchRecords::NAME,
            Self::HousingResidenceSearchRecords(_) => HousingResidenceSearchRecords::NAME,
            Self::RenameResidence(_) => RenameResidence::NAME,
            Self::RequestHousingPlacedResidences(_) => RequestHousingPlacedResidences::NAME,
            Self::RequestCommunityPlacement(_) => RequestCommunityPlacement::NAME,
            Self::RequestRandomCommunityList(_) => RequestRandomCommunityList::NAME,
            Self::RequestRandomResidenceList(_) => RequestRandomResidenceList::NAME,
            Self::RequestReturnHome(_) => RequestReturnHome::NAME,
            Self::HousingUnnamed052F(_) => HousingUnnamed052F::NAME,
            Self::VisitHousingResidence(_) => VisitHousingResidence::NAME,
            Self::HousingResidencePrivilege(_) => HousingResidencePrivilege::NAME,
            Self::HousingResult(_) => HousingResult::NAME,
            Self::SetCommunityPrivacy(_) => SetCommunityPrivacy::NAME,
            Self::BindHousingDecorUnit(_) => BindHousingDecorUnit::NAME,
            Self::HousingPlotPresentationUpdate(_) => HousingPlotPresentationUpdate::NAME,
            Self::SetResidenceEditMode(_) => SetResidenceEditMode::NAME,
            Self::InspectUnitRequest(_) => InspectUnitRequest::NAME,
            Self::InspectUnitResponse(_) => InspectUnitResponse::NAME,
            Self::ItemFlags(_) => ItemFlags::NAME,
            Self::ItemSwap(_) => ItemSwap::NAME,
            Self::ItemMove(_) => ItemMove::NAME,
            Self::ItemOperationError(_) => ItemOperationError::NAME,
            Self::ItemInstanceData(_) => ItemInstanceData::NAME,
            Self::ItemMultipliers(_) => ItemMultipliers::NAME,
            Self::ItemSlotValues(_) => ItemSlotValues::NAME,
            Self::InputKeySetRequest(_) => InputKeySetRequest::NAME,
            Self::LeavePendingRemovalInstance(_) => LeavePendingRemovalInstance::NAME,
            Self::SessionAuth(_) => SessionAuth::NAME,
            Self::LoginFlag(_) => LoginFlag::NAME,
            Self::LoginRequest(_) => LoginRequest::NAME,
            Self::LeaveWorld(_) => LeaveWorld::NAME,
            Self::CharacterInfoRequest(_) => CharacterInfoRequest::NAME,
            Self::CharacterNameReply(_) => CharacterNameReply::NAME,
            Self::CharacterInfoReply(_) => CharacterInfoReply::NAME,
            Self::MailActionResult(_) => MailActionResult::NAME,
            Self::MailList(_) => MailList::NAME,
            Self::MailRemoved(_) => MailRemoved::NAME,
            Self::MailAttachmentTaken(_) => MailAttachmentTaken::NAME,
            Self::MatchingRoleCheckResponse(_) => MatchingRoleCheckResponse::NAME,
            Self::LeaveAllQueues(_) => LeaveAllQueues::NAME,
            Self::LeaveQueue(_) => LeaveQueue::NAME,
            Self::LeaveQueueAsGroup(_) => LeaveQueueAsGroup::NAME,
            Self::MatchReadyCancel(_) => MatchReadyCancel::NAME,
            Self::MatchFinished(_) => MatchFinished::NAME,
            Self::MatchEntered(_) => MatchEntered::NAME,
            Self::MatchExited(_) => MatchExited::NAME,
            Self::MatchReadyInProgress(_) => MatchReadyInProgress::NAME,
            Self::MatchJoined(_) => MatchJoined::NAME,
            Self::MatchReadyResponse(_) => MatchReadyResponse::NAME,
            Self::MatchReady(_) => MatchReady::NAME,
            Self::PendingMemberUpdate(_) => PendingMemberUpdate::NAME,
            Self::LookForMatchReplacements(_) => LookForMatchReplacements::NAME,
            Self::LeaveGame(_) => LeaveGame::NAME,
            Self::MatchLeft(_) => MatchLeft::NAME,
            Self::QueueJoined(_) => QueueJoined::NAME,
            Self::QueueResult(_) => QueueResult::NAME,
            Self::QueueState(_) => QueueState::NAME,
            Self::QueueForMatch(_) => QueueForMatch::NAME,
            Self::RoleCheckStarted(_) => RoleCheckStarted::NAME,
            Self::MatchLookingForReplacements(_) => MatchLookingForReplacements::NAME,
            Self::QueuePartyForMatch(_) => QueuePartyForMatch::NAME,
            Self::QueueRandomMatch(_) => QueueRandomMatch::NAME,
            Self::QueueRandomPartyMatch(_) => QueueRandomPartyMatch::NAME,
            Self::StopLookingForMatchReplacements(_) => StopLookingForMatchReplacements::NAME,
            Self::MatchStoppedLookingForReplacements(_) => MatchStoppedLookingForReplacements::NAME,
            Self::TransferIntoMatch(_) => TransferIntoMatch::NAME,
            Self::MovementControlMode(_) => MovementControlMode::NAME,
            Self::ControlAck(_) => ControlAck::NAME,
            Self::SetControlledUnit(_) => SetControlledUnit::NAME,
            Self::ClientUnitCommands(_) => ClientUnitCommands::NAME,
            Self::UnitCommands(_) => UnitCommands::NAME,
            Self::ControlRevoked(_) => ControlRevoked::NAME,
            Self::ZoneChanged(_) => ZoneChanged::NAME,
            Self::ClientOptionValue(_) => ClientOptionValue::NAME,
            Self::LoginFailure(_) => LoginFailure::NAME,
            Self::DisabledGameplaySystems(_) => DisabledGameplaySystems::NAME,
            Self::PrerequisiteFailure(_) => PrerequisiteFailure::NAME,
            Self::ExperimentationOpen(_) => ExperimentationOpen::NAME,
            Self::ScanBotState(_) => ScanBotState::NAME,
            Self::ExperimentationSolved(_) => ExperimentationSolved::NAME,
            Self::SettlerBuildResult(_) => SettlerBuildResult::NAME,
            Self::SettlerDepotOpen(_) => SettlerDepotOpen::NAME,
            Self::SettlerHubStatus(_) => SettlerHubStatus::NAME,
            Self::SettlerHubReward(_) => SettlerHubReward::NAME,
            Self::SettlerBuildTier(_) => SettlerBuildTier::NAME,
            Self::SettlerGroupStatus(_) => SettlerGroupStatus::NAME,
            Self::SettlerImprovementUsed(_) => SettlerImprovementUsed::NAME,
            Self::SettlerInfrastructureComplete(_) => SettlerInfrastructureComplete::NAME,
            Self::SettlerInfrastructureUpdate(_) => SettlerInfrastructureUpdate::NAME,
            Self::SettlerInfrastructureStarted(_) => SettlerInfrastructureStarted::NAME,
            Self::SoldierBuildOpen(_) => SoldierBuildOpen::NAME,
            Self::SoldierOrdersText(_) => SoldierOrdersText::NAME,
            Self::SoldierHoldoutUnitAdd(_) => SoldierHoldoutUnitAdd::NAME,
            Self::SoldierHoldoutNextWave(_) => SoldierHoldoutNextWave::NAME,
            Self::SoldierHoldoutUnitRemove(_) => SoldierHoldoutUnitRemove::NAME,
            Self::SoldierHoldoutStatus(_) => SoldierHoldoutStatus::NAME,
            Self::SoldierHoldoutEnd(_) => SoldierHoldoutEnd::NAME,
            Self::SoldierBuildRequest(_) => SoldierBuildRequest::NAME,
            Self::SoldierWhackAMoleBurrows(_) => SoldierWhackAMoleBurrows::NAME,
            Self::SoldierHoldoutDeath(_) => SoldierHoldoutDeath::NAME,
            Self::SoldierBuildCredits(_) => SoldierBuildCredits::NAME,
            Self::SoldierTowerBuilt(_) => SoldierTowerBuilt::NAME,
            Self::CancelPendingWorldRemoval0687(_) => CancelPendingWorldRemoval0687::NAME,
            Self::CancelPendingWorldRemoval0688(_) => CancelPendingWorldRemoval0688::NAME,
            Self::PendingWorldRemovalWarning(_) => PendingWorldRemovalWarning::NAME,
            Self::ActionBarUnitPetCommand(_) => ActionBarUnitPetCommand::NAME,
            Self::ScanBotName(_) => ScanBotName::NAME,
            Self::PetFlairUnlocked(_) => PetFlairUnlocked::NAME,
            Self::PetSetStance(_) => PetSetStance::NAME,
            Self::PetStanceChanged(_) => PetStanceChanged::NAME,
            Self::PlayedTimeRequest(_) => PlayedTimeRequest::NAME,
            Self::PlayedTimeResponse(_) => PlayedTimeResponse::NAME,
            Self::PathChangeRequest(_) => PathChangeRequest::NAME,
            Self::PathChangeResult(_) => PathChangeResult::NAME,
            Self::PathRefresh(_) => PathRefresh::NAME,
            Self::PathEpisodeSnapshot(_) => PathEpisodeSnapshot::NAME,
            Self::ScavengerClueUnitRemove(_) => ScavengerClueUnitRemove::NAME,
            Self::ScavengerClueRemove(_) => ScavengerClueRemove::NAME,
            Self::ScavengerClueLocation(_) => ScavengerClueLocation::NAME,
            Self::ScavengerClueUnits(_) => ScavengerClueUnits::NAME,
            Self::PathMissionsUnlocked(_) => PathMissionsUnlocked::NAME,
            Self::PathMissionUpdate(_) => PathMissionUpdate::NAME,
            Self::PathInitialization(_) => PathInitialization::NAME,
            Self::PathUnlockRequest(_) => PathUnlockRequest::NAME,
            Self::PathUnlockResult(_) => PathUnlockResult::NAME,
            Self::PathSetCurrentEpisode(_) => PathSetCurrentEpisode::NAME,
            Self::PTRCharacterCopy(_) => PTRCharacterCopy::NAME,
            Self::PTRCharacterCopyQueued(_) => PTRCharacterCopyQueued::NAME,
            Self::PublicEventCastVote(_) => PublicEventCastVote::NAME,
            Self::PublicEventVoteStart(_) => PublicEventVoteStart::NAME,
            Self::PublicEventVoteEnd(_) => PublicEventVoteEnd::NAME,
            Self::PublicEventVoteSync(_) => PublicEventVoteSync::NAME,
            Self::PublicEventVoteTallied(_) => PublicEventVoteTallied::NAME,
            Self::QueueFinished(_) => QueueFinished::NAME,
            Self::QueueStatus(_) => QueueStatus::NAME,
            Self::RandomRollRequest(_) => RandomRollRequest::NAME,
            Self::RandomRollResult(_) => RandomRollResult::NAME,
            Self::CinematicCameraVectorReport(_) => CinematicCameraVectorReport::NAME,
            Self::CinematicCameraSplineReport(_) => CinematicCameraSplineReport::NAME,
            Self::CinematicCameraUnitReport(_) => CinematicCameraUnitReport::NAME,
            Self::CinematicState(_) => CinematicState::NAME,
            Self::CinematicWhiteOutFinished(_) => CinematicWhiteOutFinished::NAME,
            Self::LocalizedFloater(_) => LocalizedFloater::NAME,
            Self::CommunicatorText(_) => CommunicatorText::NAME,
            Self::UnitSay(_) => UnitSay::NAME,
            Self::UnitDialogBlocked(_) => UnitDialogBlocked::NAME,
            Self::CommunicatorMessage(_) => CommunicatorMessage::NAME,
            Self::StoryPanelById(_) => StoryPanelById::NAME,
            Self::StoryPanelText(_) => StoryPanelText::NAME,
            Self::UnitYell(_) => UnitYell::NAME,
            Self::RealmList(_) => RealmList::NAME,
            Self::RealmTransferResult(_) => RealmTransferResult::NAME,
            Self::PetDespawned(_) => PetDespawned::NAME,
            Self::CharacterRename(_) => CharacterRename::NAME,
            Self::SetCharacterTitle(_) => SetCharacterTitle::NAME,
            Self::ClaimDailyLoginRewards(_) => ClaimDailyLoginRewards::NAME,
            Self::OpenFortunesWorldNotify(_) => OpenFortunesWorldNotify::NAME,
            Self::ClaimPremiumLockboxKey(_) => ClaimPremiumLockboxKey::NAME,
            Self::RealmJoinRedirect(_) => RealmJoinRedirect::NAME,
            Self::RealmListRefreshRequest(_) => RealmListRefreshRequest::NAME,
            Self::ResetInstancesSlashRequest(_) => ResetInstancesSlashRequest::NAME,
            Self::RewardTrackEntryUpdate(_) => RewardTrackEntryUpdate::NAME,
            Self::ClaimRewardTrackPoint(_) => ClaimRewardTrackPoint::NAME,
            Self::ChooseActiveRewardTrack(_) => ChooseActiveRewardTrack::NAME,
            Self::RewardTracksSnapshot(_) => RewardTracksSnapshot::NAME,
            Self::RewardTrackProgressUpdate(_) => RewardTrackProgressUpdate::NAME,
            Self::CharacterSelect(_) => CharacterSelect::NAME,
            Self::SelectRealm(_) => SelectRealm::NAME,
            Self::CharacterListRequest(_) => CharacterListRequest::NAME,
            Self::SetInteraction(_) => SetInteraction::NAME,
            Self::PetSetFlairInSlot(_) => PetSetFlairInSlot::NAME,
            Self::LootList(_) => LootList::NAME,
            Self::SpellGo(_) => SpellGo::NAME,
            Self::SpellEffectRemoved(_) => SpellEffectRemoved::NAME,
            Self::SpellReflectedDamage(_) => SpellReflectedDamage::NAME,
            Self::PlayerEffectRemoved(_) => PlayerEffectRemoved::NAME,
            Self::SpellEffectDamageList(_) => SpellEffectDamageList::NAME,
            Self::SpellFinishWithReason(_) => SpellFinishWithReason::NAME,
            Self::SpellFailed(_) => SpellFailed::NAME,
            Self::SpellTargetResults(_) => SpellTargetResults::NAME,
            Self::SpellCastResult(_) => SpellCastResult::NAME,
            Self::SpellStartOwn(_) => SpellStartOwn::NAME,
            Self::SpellFinish(_) => SpellFinish::NAME,
            Self::SpellStart(_) => SpellStart::NAME,
            Self::CancelCast(_) => CancelCast::NAME,
            Self::CancelBuff(_) => CancelBuff::NAME,
            Self::SpellCooldown(_) => SpellCooldown::NAME,
            Self::SpellCooldownsCleared(_) => SpellCooldownsCleared::NAME,
            Self::SpellTargetDurationReset(_) => SpellTargetDurationReset::NAME,
            Self::SpellTargetStacks(_) => SpellTargetStacks::NAME,
            Self::SpellTargetsRemoved(_) => SpellTargetsRemoved::NAME,
            Self::SpellEffectDuration(_) => SpellEffectDuration::NAME,
            Self::SpellTargetStackRemoved(_) => SpellTargetStackRemoved::NAME,
            Self::SpellThresholdClear(_) => SpellThresholdClear::NAME,
            Self::SpellThresholdCancel(_) => SpellThresholdCancel::NAME,
            Self::SpellThresholdStart(_) => SpellThresholdStart::NAME,
            Self::SpellThresholdUpdate(_) => SpellThresholdUpdate::NAME,
            Self::SpellTargetAdded(_) => SpellTargetAdded::NAME,
            Self::SpellTargetEffectsExpired(_) => SpellTargetEffectsExpired::NAME,
            Self::StorefrontGiftOffer(_) => StorefrontGiftOffer::NAME,
            Self::StorefrontPurchaseOffer(_) => StorefrontPurchaseOffer::NAME,
            Self::StorefrontCatalogRequest(_) => StorefrontCatalogRequest::NAME,
            Self::StorefrontHistoryRequest(_) => StorefrontHistoryRequest::NAME,
            Self::ReportBug(_) => ReportBug::NAME,
            Self::SupportStuck(_) => SupportStuck::NAME,
            Self::TakeAccountItem(_) => TakeAccountItem::NAME,
            Self::TaxiLanding(_) => TaxiLanding::NAME,
            Self::ServerTimeOfDay(_) => ServerTimeOfDay::NAME,
            Self::CraftingAdditive(_) => CraftingAdditive::NAME,
            Self::ProfessionModifiers(_) => ProfessionModifiers::NAME,
            Self::CraftingAbandon(_) => CraftingAbandon::NAME,
            Self::TradeskillPickTalent(_) => TradeskillPickTalent::NAME,
            Self::CraftingCompleteCircuit(_) => CraftingCompleteCircuit::NAME,
            Self::CraftingComplete(_) => CraftingComplete::NAME,
            Self::CraftingCraftItemCatalyst(_) => CraftingCraftItemCatalyst::NAME,
            Self::CraftingCraftItem(_) => CraftingCraftItem::NAME,
            Self::CraftingFinish(_) => CraftingFinish::NAME,
            Self::CraftingCurrentCraft(_) => CraftingCurrentCraft::NAME,
            Self::ProfessionsLoad(_) => ProfessionsLoad::NAME,
            Self::TradeskillLearn(_) => TradeskillLearn::NAME,
            Self::TradeskillResetTalents(_) => TradeskillResetTalents::NAME,
            Self::RuneSlotAdd(_) => RuneSlotAdd::NAME,
            Self::RuneSlotClear(_) => RuneSlotClear::NAME,
            Self::RuneInstall(_) => RuneInstall::NAME,
            Self::RuneSlotReroll(_) => RuneSlotReroll::NAME,
            Self::TradeskillSigilResult(_) => TradeskillSigilResult::NAME,
            Self::SchematicRemoveLearned(_) => SchematicRemoveLearned::NAME,
            Self::SchematicAddLearned(_) => SchematicAddLearned::NAME,
            Self::ProfessionUpdate(_) => ProfessionUpdate::NAME,
            Self::TradeskillRelearnCooldown(_) => TradeskillRelearnCooldown::NAME,
            Self::RealmTransferDestinations(_) => RealmTransferDestinations::NAME,
            Self::VehiclePassengerAdded(_) => VehiclePassengerAdded::NAME,
            Self::PlayUnitVoiceSound(_) => PlayUnitVoiceSound::NAME,
            Self::UnitAware(_) => UnitAware::NAME,
            Self::UnitCCStateSet(_) => UnitCCStateSet::NAME,
            Self::UnitCCStateRemove(_) => UnitCCStateRemove::NAME,
            Self::UnitDisplayFlags(_) => UnitDisplayFlags::NAME,
            Self::UnitDeathState(_) => UnitDeathState::NAME,
            Self::DuelAccepted(_) => DuelAccepted::NAME,
            Self::DuelFinished(_) => DuelFinished::NAME,
            Self::DuelBegin(_) => DuelBegin::NAME,
            Self::DuelRequest(_) => DuelRequest::NAME,
            Self::UnitEvaded(_) => UnitEvaded::NAME,
            Self::UnitCombatState(_) => UnitCombatState::NAME,
            Self::UnitMountLink(_) => UnitMountLink::NAME,
            Self::LootOwnerCleared(_) => LootOwnerCleared::NAME,
            Self::LootRollChoiceNotice(_) => LootRollChoiceNotice::NAME,
            Self::LootRollResult(_) => LootRollResult::NAME,
            Self::UnitDestroyedByEvent(_) => UnitDestroyedByEvent::NAME,
            Self::LootItemNotice(_) => LootItemNotice::NAME,
            Self::UnitScanCreatureInfo(_) => UnitScanCreatureInfo::NAME,
            Self::UnitScanState(_) => UnitScanState::NAME,
            Self::UnitScanSpecimenSurvey(_) => UnitScanSpecimenSurvey::NAME,
            Self::UnitScanFieldStudy(_) => UnitScanFieldStudy::NAME,
            Self::UnitSettlerImprovementInfo(_) => UnitSettlerImprovementInfo::NAME,
            Self::SettlerHubValues(_) => SettlerHubValues::NAME,
            Self::UnitPath(_) => UnitPath::NAME,
            Self::VehiclePassengerRemoved(_) => VehiclePassengerRemoved::NAME,
            Self::UnitIndexedValue(_) => UnitIndexedValue::NAME,
            Self::UnitStealth(_) => UnitStealth::NAME,
            Self::UnitUnaware(_) => UnitUnaware::NAME,
            Self::UnitModelUpdate(_) => UnitModelUpdate::NAME,
            Self::UnitTargetThreat(_) => UnitTargetThreat::NAME,
            Self::TargetThreatList(_) => TargetThreatList::NAME,
            Self::UnitThreatEntry(_) => UnitThreatEntry::NAME,
            Self::VendorItems(_) => VendorItems::NAME,
            Self::CostumeUnlockItemFromInventory(_) => CostumeUnlockItemFromInventory::NAME,
            Self::AbilityCharges(_) => AbilityCharges::NAME,
            Self::PlayerCounterUpdate(_) => PlayerCounterUpdate::NAME,
            Self::RewardProperties(_) => RewardProperties::NAME,
            Self::PlayerHealth(_) => PlayerHealth::NAME,
            Self::UnitItemVisuals(_) => UnitItemVisuals::NAME,
            Self::UnitAffiliationUpdate(_) => UnitAffiliationUpdate::NAME,
            Self::UnitStatFloat(_) => UnitStatFloat::NAME,
            Self::UnitHealth(_) => UnitHealth::NAME,
            Self::UnitStatInteger(_) => UnitStatInteger::NAME,
            Self::UnitProperties(_) => UnitProperties::NAME,
            Self::UnitPostureStateUpdate(_) => UnitPostureStateUpdate::NAME,
            Self::UnitStatMax(_) => UnitStatMax::NAME,
            Self::ItemUseRequest(_) => ItemUseRequest::NAME,
            Self::AccountCurrencyList(_) => AccountCurrencyList::NAME,
            Self::AccountCurrencyUpdate(_) => AccountCurrencyUpdate::NAME,
            Self::AccountItemList(_) => AccountItemList::NAME,
            Self::DailyLoginRewardState(_) => DailyLoginRewardState::NAME,
            Self::AccountOperationResults(_) => AccountOperationResults::NAME,
            Self::AccountEntitlementUpdate(_) => AccountEntitlementUpdate::NAME,
            Self::AccountItemAdd(_) => AccountItemAdd::NAME,
            Self::AccountPendingItemAdd(_) => AccountPendingItemAdd::NAME,
            Self::AccountPendingItemsClear(_) => AccountPendingItemsClear::NAME,
            Self::AccountPendingItemsList(_) => AccountPendingItemsList::NAME,
            Self::AccountItemRemove(_) => AccountItemRemove::NAME,
            Self::AccountPendingItemGroupRemove(_) => AccountPendingItemGroupRemove::NAME,
            Self::AccountTier(_) => AccountTier::NAME,
            Self::StoreCatalogReady(_) => StoreCatalogReady::NAME,
            Self::StoreCatalogHeader(_) => StoreCatalogHeader::NAME,
            Self::StoreCatalogUpdated(_) => StoreCatalogUpdated::NAME,
            Self::StoreCatalogOffers(_) => StoreCatalogOffers::NAME,
            Self::StorePurchaseOfferResult(_) => StorePurchaseOfferResult::NAME,
            Self::StoreGiftOfferResult(_) => StoreGiftOfferResult::NAME,
            Self::StorePurchaseHistory(_) => StorePurchaseHistory::NAME,
            Self::MovementSendIntervalUpdate(_) => MovementSendIntervalUpdate::NAME,
            Self::CancelCommodityOrder(_) => CancelCommodityOrder::NAME,
            Self::CancelItemAuction(_) => CancelItemAuction::NAME,
            Self::ChallengeSharedPrompt(_) => ChallengeSharedPrompt::NAME,
            Self::ChallengeShareTimedOut(_) => ChallengeShareTimedOut::NAME,
            Self::LootMasterAssign(_) => LootMasterAssign::NAME,
            Self::ItemCharges(_) => ItemCharges::NAME,
            Self::HideInstanceGameModeDialog(_) => HideInstanceGameModeDialog::NAME,
            Self::ElderPointsLimitReached(_) => ElderPointsLimitReached::NAME,
            Self::CountdownTimer(_) => CountdownTimer::NAME,
            Self::GalacticArchiveReset(_) => GalacticArchiveReset::NAME,
            Self::GalacticArchiveUnlockRequest(_) => GalacticArchiveUnlockRequest::NAME,
            Self::GalacticArchiveArticleUpdate(_) => GalacticArchiveArticleUpdate::NAME,
            Self::GalacticArchiveSetViewed(_) => GalacticArchiveSetViewed::NAME,
            Self::ShowGuildHolomark(_) => ShowGuildHolomark::NAME,
            Self::SetPlayerPreferenceOption(_) => SetPlayerPreferenceOption::NAME,
            Self::QuestObjectiveLocationUpdate(_) => QuestObjectiveLocationUpdate::NAME,
            Self::PublicEventLiveStatsUpdate(_) => PublicEventLiveStatsUpdate::NAME,
            Self::PublicEventLocationUpdate(_) => PublicEventLocationUpdate::NAME,
            Self::PublicEventObjectiveSecondaryUpdate(_) => PublicEventObjectiveSecondaryUpdate::NAME,
            Self::PublicEventObjectiveRegionUpdate(_) => PublicEventObjectiveRegionUpdate::NAME,
            Self::PublicEventTeamChange(_) => PublicEventTeamChange::NAME,
            Self::PveRatingUpdate(_) => PveRatingUpdate::NAME,
            Self::PvpFlagCooldownClear(_) => PvpFlagCooldownClear::NAME,
            Self::PvpFlagCooldownSet(_) => PvpFlagCooldownSet::NAME,
            Self::PvpRatingSnapshot(_) => PvpRatingSnapshot::NAME,
            Self::RapidTransportRequest(_) => RapidTransportRequest::NAME,
            Self::CommitCharacterCustomization(_) => CommitCharacterCustomization::NAME,
            Self::RepairItemCompleted(_) => RepairItemCompleted::NAME,
            Self::ResetSingleInstance(_) => ResetSingleInstance::NAME,
            Self::ShowInstanceRestrictedDialog(_) => ShowInstanceRestrictedDialog::NAME,
            Self::SetClassInnateAbilityIndex(_) => SetClassInnateAbilityIndex::NAME,
            Self::PlayerPhaseMasks(_) => PlayerPhaseMasks::NAME,
            Self::QuestWorldStateUpdate(_) => QuestWorldStateUpdate::NAME,
            Self::TogglePvpFlags(_) => TogglePvpFlags::NAME,
            Self::PlayAlertSound(_) => PlayAlertSound::NAME,
            Self::ActivateToggledSpell(_) => ActivateToggledSpell::NAME,
            Self::Sprint(_) => Sprint::NAME,
            Self::UnitTaggedByMe(_) => UnitTaggedByMe::NAME,
            Self::ElderPointsGained(_) => ElderPointsGained::NAME,
            Self::VanityPetUnlocked(_) => VanityPetUnlocked::NAME,
            Self::PlayerPrimeLevels(_) => PlayerPrimeLevels::NAME,
            Self::ChatChannelJoinRequest(_) => ChatChannelJoinRequest::NAME,
            Self::ChatChannelKick(_) => ChatChannelKick::NAME,
            Self::ChatChannelLeave(_) => ChatChannelLeave::NAME,
            Self::ChatChannelSetModerator(_) => ChatChannelSetModerator::NAME,
            Self::ChatChannelSetMute(_) => ChatChannelSetMute::NAME,
            Self::ChatChannelPassOwner(_) => ChatChannelPassOwner::NAME,
            Self::ChatChannelSetPassword(_) => ChatChannelSetPassword::NAME,
            Self::ChatChannelRequestMembers(_) => ChatChannelRequestMembers::NAME,
            Self::PetFlairCleared(_) => PetFlairCleared::NAME,
            Self::ClientEventTelemetry(_) => ClientEventTelemetry::NAME,
            Self::ClientDiagnosticReport(_) => ClientDiagnosticReport::NAME,
            Self::ClientRenderProfilerStats(_) => ClientRenderProfilerStats::NAME,
            Self::NetworkBandwidthStats(_) => NetworkBandwidthStats::NAME,
            Self::ClientFramePerformanceStats(_) => ClientFramePerformanceStats::NAME,
            Self::SetClientOptionFlags(_) => SetClientOptionFlags::NAME,
            Self::SetCombatLogDisableFlags(_) => SetCombatLogDisableFlags::NAME,
            Self::CommodityOrderFilledPartial(_) => CommodityOrderFilledPartial::NAME,
            Self::CommodityOrderRemoved(_) => CommodityOrderRemoved::NAME,
            Self::CommodityInfoResults(_) => CommodityInfoResults::NAME,
            Self::CommunityRenameResult(_) => CommunityRenameResult::NAME,
            Self::ContractGoodQualityChanged(_) => ContractGoodQualityChanged::NAME,
            Self::CostumeItemUnlockBatchResult(_) => CostumeItemUnlockBatchResult::NAME,
            Self::UnitVisualEffects(_) => UnitVisualEffects::NAME,
            Self::UnitVisualEffect(_) => UnitVisualEffect::NAME,
            Self::UnitVisualGroup(_) => UnitVisualGroup::NAME,
            Self::CancelCREDDOrder(_) => CancelCREDDOrder::NAME,
            Self::RequestCREDDExchangeInfo(_) => RequestCREDDExchangeInfo::NAME,
            Self::CustomerSurveyRequest(_) => CustomerSurveyRequest::NAME,
            Self::CustomerSurveySendResult(_) => CustomerSurveySendResult::NAME,
            Self::FriendshipAccountAddByEmail(_) => FriendshipAccountAddByEmail::NAME,
            Self::FriendshipAccountAddByUpgrade(_) => FriendshipAccountAddByUpgrade::NAME,
            Self::FriendshipAccountCharacterOnlineUpdate(_) => FriendshipAccountCharacterOnlineUpdate::NAME,
            Self::FriendshipAccountCharacterOffline(_) => FriendshipAccountCharacterOffline::NAME,
            Self::FriendshipSetPublicDisplayName(_) => FriendshipSetPublicDisplayName::NAME,
            Self::FriendshipAccountDisplayNameUpdate(_) => FriendshipAccountDisplayNameUpdate::NAME,
            Self::FriendshipAccountSetPrivateData(_) => FriendshipAccountSetPrivateData::NAME,
            Self::FriendshipSetIgnoreStrangerInvites(_) => FriendshipSetIgnoreStrangerInvites::NAME,
            Self::FriendshipAccountInvitesSnapshot(_) => FriendshipAccountInvitesSnapshot::NAME,
            Self::FriendshipAccountInviteRemoved(_) => FriendshipAccountInviteRemoved::NAME,
            Self::FriendshipAccountInviteRespond(_) => FriendshipAccountInviteRespond::NAME,
            Self::FriendshipAccountInviteMarkSeen(_) => FriendshipAccountInviteMarkSeen::NAME,
            Self::FriendshipAccountFriendsSnapshot(_) => FriendshipAccountFriendsSnapshot::NAME,
            Self::FriendshipAccountLocationUpdate(_) => FriendshipAccountLocationUpdate::NAME,
            Self::FriendshipAccountPersonalFlagsUpdate(_) => FriendshipAccountPersonalFlagsUpdate::NAME,
            Self::FriendshipAccountPersonalStatusSnapshot(_) => FriendshipAccountPersonalStatusSnapshot::NAME,
            Self::FriendshipSetAccountPresenceState(_) => FriendshipSetAccountPresenceState::NAME,
            Self::FriendshipAccountPresenceUpdate(_) => FriendshipAccountPresenceUpdate::NAME,
            Self::FriendshipSetPublicNote(_) => FriendshipSetPublicNote::NAME,
            Self::FriendshipAccountPublicNoteUpdate(_) => FriendshipAccountPublicNoteUpdate::NAME,
            Self::FriendshipAccountPrivateNoteUpdate(_) => FriendshipAccountPrivateNoteUpdate::NAME,
            Self::FriendshipAccountRemove(_) => FriendshipAccountRemove::NAME,
            Self::FriendshipAccountRemoved(_) => FriendshipAccountRemoved::NAME,
            Self::FriendshipAccountLastOnlineUpdate(_) => FriendshipAccountLastOnlineUpdate::NAME,
            Self::FriendshipAccountCharacterLevelUpdate(_) => FriendshipAccountCharacterLevelUpdate::NAME,
            Self::FriendshipSetAutoResponseMessages(_) => FriendshipSetAutoResponseMessages::NAME,
            Self::FriendshipGetLocationsRequest(_) => FriendshipGetLocationsRequest::NAME,
            Self::FriendshipLocationsResponse(_) => FriendshipLocationsResponse::NAME,
            Self::FriendshipCharacterLevelUpdate(_) => FriendshipCharacterLevelUpdate::NAME,
            Self::FriendshipSetNoteByIdentity(_) => FriendshipSetNoteByIdentity::NAME,
            Self::FriendshipSetNoteByName(_) => FriendshipSetNoteByName::NAME,
            Self::FriendshipNoteUpdated(_) => FriendshipNoteUpdated::NAME,
            Self::FriendshipTypeUpdated(_) => FriendshipTypeUpdated::NAME,
            Self::ServerConsoleCommand(_) => ServerConsoleCommand::NAME,
            Self::RequestCommodityInfo(_) => RequestCommodityInfo::NAME,
            Self::RequestCREDDHistory(_) => RequestCREDDHistory::NAME,
            Self::RequestOwnedCommodityOrders(_) => RequestOwnedCommodityOrders::NAME,
            Self::RequestOwnedItemAuctions(_) => RequestOwnedItemAuctions::NAME,
            Self::GiftPendingItemGroupToAccount(_) => GiftPendingItemGroupToAccount::NAME,
            Self::GiftPendingItemGroupToCharacter(_) => GiftPendingItemGroupToCharacter::NAME,
            Self::ConfirmPartialUnlockRequest(_) => ConfirmPartialUnlockRequest::NAME,
            Self::GroupGotoInstance(_) => GroupGotoInstance::NAME,
            Self::GroupInstanceDifficultyChanged(_) => GroupInstanceDifficultyChanged::NAME,
            Self::GroupJoinRequest(_) => GroupJoinRequest::NAME,
            Self::GroupJoinRequested(_) => GroupJoinRequested::NAME,
            Self::GroupLeaderPhaseChanged(_) => GroupLeaderPhaseChanged::NAME,
            Self::GroupMemberMatchPenalties(_) => GroupMemberMatchPenalties::NAME,
            Self::GroupMentorAreaDialogClosed(_) => GroupMentorAreaDialogClosed::NAME,
            Self::GroupCancelMentoring(_) => GroupCancelMentoring::NAME,
            Self::GroupAcceptMentoring(_) => GroupAcceptMentoring::NAME,
            Self::GroupReferral(_) => GroupReferral::NAME,
            Self::GroupRequestResponse(_) => GroupRequestResponse::NAME,
            Self::GroupRequestResult(_) => GroupRequestResult::NAME,
            Self::GroupSetMemberOrder(_) => GroupSetMemberOrder::NAME,
            Self::GroupMaxSizeChanged(_) => GroupMaxSizeChanged::NAME,
            Self::GroupSwapMemberOrder(_) => GroupSwapMemberOrder::NAME,
            Self::GroupMemberPrimeLevels(_) => GroupMemberPrimeLevels::NAME,
            Self::GuildBankItemAdded(_) => GuildBankItemAdded::NAME,
            Self::GuildBankItemRemoved(_) => GuildBankItemRemoved::NAME,
            Self::GuildBankMoveItem(_) => GuildBankMoveItem::NAME,
            Self::GuildBankTransferItem(_) => GuildBankTransferItem::NAME,
            Self::GuildBankItemStackUpdate(_) => GuildBankItemStackUpdate::NAME,
            Self::GuildBankOpenTab(_) => GuildBankOpenTab::NAME,
            Self::GuildBankTabCountUpdate(_) => GuildBankTabCountUpdate::NAME,
            Self::GuildBankTabNamesUpdate(_) => GuildBankTabNamesUpdate::NAME,
            Self::GuildBankTabSnapshot(_) => GuildBankTabSnapshot::NAME,
            Self::GuildClassificationUpdate(_) => GuildClassificationUpdate::NAME,
            Self::GuildCreate(_) => GuildCreate::NAME,
            Self::GuildEventLogAdded(_) => GuildEventLogAdded::NAME,
            Self::GuildEventLogList(_) => GuildEventLogList::NAME,
            Self::GuildEventLogRemoved(_) => GuildEventLogRemoved::NAME,
            Self::GuildFlagsUpdate(_) => GuildFlagsUpdate::NAME,
            Self::GuildCurrencyAndInfluenceUpdate(_) => GuildCurrencyAndInfluenceUpdate::NAME,
            Self::GuildInfoMessageUpdate(_) => GuildInfoMessageUpdate::NAME,
            Self::GuildInviteRespond(_) => GuildInviteRespond::NAME,
            Self::GuildInviteNotify(_) => GuildInviteNotify::NAME,
            Self::GuildJoined(_) => GuildJoined::NAME,
            Self::GuildLeft(_) => GuildLeft::NAME,
            Self::GuildSnapshot(_) => GuildSnapshot::NAME,
            Self::GuildRecruitmentAvailabilityUpdate(_) => GuildRecruitmentAvailabilityUpdate::NAME,
            Self::GuildRosterBatch(_) => GuildRosterBatch::NAME,
            Self::GuildBankWithdrawUpdate(_) => GuildBankWithdrawUpdate::NAME,
            Self::GuildMemberRemoved(_) => GuildMemberRemoved::NAME,
            Self::GuildMemberUpdated(_) => GuildMemberUpdated::NAME,
            Self::GuildMessageOfTheDayUpdate(_) => GuildMessageOfTheDayUpdate::NAME,
            Self::GuildModifyStandard(_) => GuildModifyStandard::NAME,
            Self::GuildBankTransferMoney(_) => GuildBankTransferMoney::NAME,
            Self::GuildNameplateChange(_) => GuildNameplateChange::NAME,
            Self::UnitGuildNameplateChanged(_) => UnitGuildNameplateChanged::NAME,
            Self::GuildRenamed(_) => GuildRenamed::NAME,
            Self::GuildOperation(_) => GuildOperation::NAME,
            Self::GuildActivatePerk(_) => GuildActivatePerk::NAME,
            Self::GuildRenameBankTab(_) => GuildRenameBankTab::NAME,
            Self::GuildPerkActivated(_) => GuildPerkActivated::NAME,
            Self::GuildPerkDeactivated(_) => GuildPerkDeactivated::NAME,
            Self::GuildPerkUnlocked(_) => GuildPerkUnlocked::NAME,
            Self::GuildPvpStatsUpdate(_) => GuildPvpStatsUpdate::NAME,
            Self::GuildQueueStateChanged(_) => GuildQueueStateChanged::NAME,
            Self::GuildRanksUpdate(_) => GuildRanksUpdate::NAME,
            Self::GuildResult(_) => GuildResult::NAME,
            Self::GuildBankResult(_) => GuildBankResult::NAME,
            Self::GuildSetStandard(_) => GuildSetStandard::NAME,
            Self::GuildStandardChanged(_) => GuildStandardChanged::NAME,
            Self::UnitGuildMembershipsUpdate(_) => UnitGuildMembershipsUpdate::NAME,
            Self::ICCommJoinChannelRequest(_) => ICCommJoinChannelRequest::NAME,
            Self::ICCommJoinResult(_) => ICCommJoinResult::NAME,
            Self::ICCommChannelJoined(_) => ICCommChannelJoined::NAME,
            Self::ICCommLeaveChannel(_) => ICCommLeaveChannel::NAME,
            Self::ICCommChannelLeft(_) => ICCommChannelLeft::NAME,
            Self::ICCommSendMessage(_) => ICCommSendMessage::NAME,
            Self::ICCommSendMessageResult(_) => ICCommSendMessageResult::NAME,
            Self::ICCommThrottledNotify(_) => ICCommThrottledNotify::NAME,
            Self::ICCommChannelMessage(_) => ICCommChannelMessage::NAME,
            Self::InstanceSetBusy(_) => InstanceSetBusy::NAME,
            Self::PlaceItemAuctionBid(_) => PlaceItemAuctionBid::NAME,
            Self::ItemAuctionBidPosted(_) => ItemAuctionBidPosted::NAME,
            Self::ItemAuctionBidResult(_) => ItemAuctionBidResult::NAME,
            Self::ItemAuctionExpired(_) => ItemAuctionExpired::NAME,
            Self::ItemAuctionOutbid(_) => ItemAuctionOutbid::NAME,
            Self::ItemAuctionSearchResults(_) => ItemAuctionSearchResults::NAME,
            Self::ItemAuctionWon(_) => ItemAuctionWon::NAME,
            Self::ItemAuctionCancelResult(_) => ItemAuctionCancelResult::NAME,
            Self::MailItemDeprecationAlert(_) => MailItemDeprecationAlert::NAME,
            Self::KeyBindingSetData(_) => KeyBindingSetData::NAME,
            Self::SetCurrentInputKeySet(_) => SetCurrentInputKeySet::NAME,
            Self::PveLeaderboardData(_) => PveLeaderboardData::NAME,
            Self::PvpLeaderboardData(_) => PvpLeaderboardData::NAME,
            Self::EldanForgeRequest(_) => EldanForgeRequest::NAME,
            Self::MatchingRatedPvpState(_) => MatchingRatedPvpState::NAME,
            Self::MatchingEligibilityUpdate(_) => MatchingEligibilityUpdate::NAME,
            Self::MatchVoteKickInitiate(_) => MatchVoteKickInitiate::NAME,
            Self::MatchVoteSurrenderInitiate(_) => MatchVoteSurrenderInitiate::NAME,
            Self::MatchingPenaltyUpdate(_) => MatchingPenaltyUpdate::NAME,
            Self::PvpDeathmatchPoolUpdate(_) => PvpDeathmatchPoolUpdate::NAME,
            Self::MatchingPvpInactivityAlert(_) => MatchingPvpInactivityAlert::NAME,
            Self::PvpKillNotification(_) => PvpKillNotification::NAME,
            Self::PvpMatchStateInit(_) => PvpMatchStateInit::NAME,
            Self::PvpMatchFinished(_) => PvpMatchFinished::NAME,
            Self::PvpMatchStateUpdate(_) => PvpMatchStateUpdate::NAME,
            Self::PvpRatingUpdate(_) => PvpRatingUpdate::NAME,
            Self::PvpMatchTeamInfo(_) => PvpMatchTeamInfo::NAME,
            Self::MatchRoleCheckMemberNotice(_) => MatchRoleCheckMemberNotice::NAME,
            Self::MatchQueueDebugDump(_) => MatchQueueDebugDump::NAME,
            Self::MatchVoteKickCanceled(_) => MatchVoteKickCanceled::NAME,
            Self::MatchVoteKickFailed(_) => MatchVoteKickFailed::NAME,
            Self::MatchVoteKickBegin(_) => MatchVoteKickBegin::NAME,
            Self::MatchVoteKickResult(_) => MatchVoteKickResult::NAME,
            Self::MatchCastVoteKick(_) => MatchCastVoteKick::NAME,
            Self::MatchVoteKickSucceeded(_) => MatchVoteKickSucceeded::NAME,
            Self::MatchVoteSurrenderEnd(_) => MatchVoteSurrenderEnd::NAME,
            Self::MatchVoteSurrenderBegin(_) => MatchVoteSurrenderBegin::NAME,
            Self::MatchVoteSurrenderResult(_) => MatchVoteSurrenderResult::NAME,
            Self::MatchCastVoteSurrender(_) => MatchCastVoteSurrender::NAME,
            Self::MatchingAverageWaitTimeUpdate(_) => MatchingAverageWaitTimeUpdate::NAME,
            Self::OwnedCommodityOrders(_) => OwnedCommodityOrders::NAME,
            Self::OwnedItemAuctions(_) => OwnedItemAuctions::NAME,
            Self::PetCustomizationFailed(_) => PetCustomizationFailed::NAME,
            Self::ReportPlayerSpamOrAbuse(_) => ReportPlayerSpamOrAbuse::NAME,
            Self::SubmitSupportTicket(_) => SubmitSupportTicket::NAME,
            Self::PostCommodityOrder(_) => PostCommodityOrder::NAME,
            Self::PostCommodityOrderResult(_) => PostCommodityOrderResult::NAME,
            Self::PostItemAuction(_) => PostItemAuction::NAME,
            Self::PostItemAuctionResult(_) => PostItemAuctionResult::NAME,
            Self::PrimalMatrixStateUpdate(_) => PrimalMatrixStateUpdate::NAME,
            Self::InitiatePTRCharacterCopyInWorld(_) => InitiatePTRCharacterCopyInWorld::NAME,
            Self::PublicEventBombDropped(_) => PublicEventBombDropped::NAME,
            Self::PublicEventBombStatus(_) => PublicEventBombStatus::NAME,
            Self::PublicEventObjectiveStartNotify(_) => PublicEventObjectiveStartNotify::NAME,
            Self::PublicEventRequestScoreboard(_) => PublicEventRequestScoreboard::NAME,
            Self::ActivePublicEventState(_) => ActivePublicEventState::NAME,
            Self::RaidInfoRequest(_) => RaidInfoRequest::NAME,
            Self::RaidInfoResponse(_) => RaidInfoResponse::NAME,
            Self::GenericMapNodeState(_) => GenericMapNodeState::NAME,
            Self::GenericMapNodeSelect(_) => GenericMapNodeSelect::NAME,
            Self::GenericMapShow(_) => GenericMapShow::NAME,
            Self::StoryPanelDialogHide(_) => StoryPanelDialogHide::NAME,
            Self::RealmFirstAchievementAnnounce(_) => RealmFirstAchievementAnnounce::NAME,
            Self::RealmMessages(_) => RealmMessages::NAME,
            Self::RedeemCREDD(_) => RedeemCREDD::NAME,
            Self::VisualEffectsEnd(_) => VisualEffectsEnd::NAME,
            Self::VisualEffectEnd(_) => VisualEffectEnd::NAME,
            Self::UnitVisualEffectsEnd(_) => UnitVisualEffectsEnd::NAME,
            Self::RenameCommunity(_) => RenameCommunity::NAME,
            Self::PvpLeaderboardRequest(_) => PvpLeaderboardRequest::NAME,
            Self::PveLeaderboardRequest(_) => PveLeaderboardRequest::NAME,
            Self::PlayerLevelUpBroadcastRequest(_) => PlayerLevelUpBroadcastRequest::NAME,
            Self::ReturnPendingGift(_) => ReturnPendingGift::NAME,
            Self::RewardRotationGrantRemove(_) => RewardRotationGrantRemove::NAME,
            Self::RewardRotationGrantsSnapshot(_) => RewardRotationGrantsSnapshot::NAME,
            Self::RewardRotationGrantUpdate(_) => RewardRotationGrantUpdate::NAME,
            Self::RewardRotationsUpdate(_) => RewardRotationsUpdate::NAME,
            Self::RewardRotationGrantAdd(_) => RewardRotationGrantAdd::NAME,
            Self::RequestRewardRotationUpdate(_) => RequestRewardRotationUpdate::NAME,
            Self::RequestItemAuctions(_) => RequestItemAuctions::NAME,
            Self::DestinationArrowUpdate(_) => DestinationArrowUpdate::NAME,
            Self::SpellInteractionResult(_) => SpellInteractionResult::NAME,
            Self::SplineCreate(_) => SplineCreate::NAME,
            Self::SplineCloneOffset(_) => SplineCloneOffset::NAME,
            Self::SplineDestroy(_) => SplineDestroy::NAME,
            Self::SplineKeepAliveQuery(_) => SplineKeepAliveQuery::NAME,
            Self::SteamAuthSessionTicket(_) => SteamAuthSessionTicket::NAME,
            Self::StorefrontCompleteOrderVirtualCurrencyPackage(_) => StorefrontCompleteOrderVirtualCurrencyPackage::NAME,
            Self::StorefrontPurchaseVirtualCurrencyPackage(_) => StorefrontPurchaseVirtualCurrencyPackage::NAME,
            Self::SummonVanityPet(_) => SummonVanityPet::NAME,
            Self::SubmitSuggestion(_) => SubmitSuggestion::NAME,
            Self::WorldSessionResetTrigger(_) => WorldSessionResetTrigger::NAME,
            Self::MapTrackedUnitDisable(_) => MapTrackedUnitDisable::NAME,
            Self::MapTrackedUnitUpdate(_) => MapTrackedUnitUpdate::NAME,
            Self::UnitTetherAnchor(_) => UnitTetherAnchor::NAME,
            Self::PlayerModifierRemove(_) => PlayerModifierRemove::NAME,
            Self::UnitMiniMapMarkerChanged(_) => UnitMiniMapMarkerChanged::NAME,
            Self::LootItemLootable(_) => LootItemLootable::NAME,
            Self::UnitVisibility(_) => UnitVisibility::NAME,
            Self::PublicEventUnitSnapshot(_) => PublicEventUnitSnapshot::NAME,
            Self::PublicEventUnitDelta(_) => PublicEventUnitDelta::NAME,
            Self::UnitPvpFlagsUpdate(_) => UnitPvpFlagsUpdate::NAME,
            Self::UnitLinkTargetUpdate(_) => UnitLinkTargetUpdate::NAME,
            Self::PlayerModifierSet(_) => PlayerModifierSet::NAME,
            Self::CharacterEntitlementUpdate(_) => CharacterEntitlementUpdate::NAME,
            Self::UnitExperienceGainList(_) => UnitExperienceGainList::NAME,
            Self::UnitIdListUpdate(_) => UnitIdListUpdate::NAME,
            Self::UnitGroupChanged(_) => UnitGroupChanged::NAME,
            Self::UnitAuxiliaryValueUpdate(_) => UnitAuxiliaryValueUpdate::NAME,
            Self::UnitTaggerUpdate(_) => UnitTaggerUpdate::NAME,
            Self::UnitHealthCeiling(_) => UnitHealthCeiling::NAME,
            Self::UnitHealthFloor(_) => UnitHealthFloor::NAME,
            Self::SpellCastWithServiceToken(_) => SpellCastWithServiceToken::NAME,
            Self::WarPartyBossTokensUpdate(_) => WarPartyBossTokensUpdate::NAME,
            Self::WarPartyMatchResults(_) => WarPartyMatchResults::NAME,
            Self::WarPartyListBossTokensRequest(_) => WarPartyListBossTokensRequest::NAME,
            Self::WarplotBattleStateUpdate(_) => WarplotBattleStateUpdate::NAME,
            Self::WhoRequest(_) => WhoRequest::NAME,
            Self::WhoResponse(_) => WhoResponse::NAME,
            Self::ZoneMapUpdateHexGroup(_) => ZoneMapUpdateHexGroup::NAME,
            Self::AccountEntitlements(_) => AccountEntitlements::NAME,
            Self::AccountItemCooldowns(_) => AccountItemCooldowns::NAME,
            Self::AccountWeeklyOmnibits(_) => AccountWeeklyOmnibits::NAME,
            Self::AccountPrivilegeRestrictionUpdate(_) => AccountPrivilegeRestrictionUpdate::NAME,
            Self::AccountSupportTicketResult(_) => AccountSupportTicketResult::NAME,
            Self::AccountItemCooldownUpdate(_) => AccountItemCooldownUpdate::NAME,
            Self::AccountPendingItemRemove(_) => AccountPendingItemRemove::NAME,
            Self::AccountWalletUpdate(_) => AccountWalletUpdate::NAME,
            Self::CharacterGenericUnlockList(_) => CharacterGenericUnlockList::NAME,
            Self::CharacterGenericUnlockAdded(_) => CharacterGenericUnlockAdded::NAME,
            Self::AccountGenericUnlockAdded(_) => AccountGenericUnlockAdded::NAME,
            Self::AccountGenericUnlockSnapshot(_) => AccountGenericUnlockSnapshot::NAME,
            Self::GenericUnlockResult(_) => GenericUnlockResult::NAME,
            Self::StoreError(_) => StoreError::NAME,
            Self::StoreCompleteOrderVirtualCurrencyPackageResult(_) => StoreCompleteOrderVirtualCurrencyPackageResult::NAME,
            Self::StorePurchaseVirtualCurrencyPackageResult(_) => StorePurchaseVirtualCurrencyPackageResult::NAME,
        }
    }

    pub fn encode_payload(&self) -> Result<Vec<u8>, EncodeError> {
        let mut w = BitWriter::new();
        match self {
            Self::Ping(m) => m.encode(&mut w)?,
            Self::Pong(m) => m.encode(&mut w)?,
            Self::NoOp(m) => m.encode(&mut w)?,
            Self::ServerHello(m) => m.encode(&mut w)?,
            Self::MaxCharacterLevelAchieved(m) => m.encode(&mut w)?,
            Self::WorldEntered(m) => m.encode(&mut w)?,
            Self::PetSpawned(m) => m.encode(&mut w)?,
            Self::ActionBarPetCommand(m) => m.encode(&mut w)?,
            Self::InboundPregameEnvelope(m) => m.encode(&mut w)?,
            Self::ItemTraders(m) => m.encode(&mut w)?,
            Self::LogoutUpdate(m) => m.encode(&mut w)?,
            Self::CastIndexedAction(m) => m.encode(&mut w)?,
            Self::ActivateTarget(m) => m.encode(&mut w)?,
            Self::ActivateUnit(m) => m.encode(&mut w)?,
            Self::CastTableSpell(m) => m.encode(&mut w)?,
            Self::CastAbilitySlot(m) => m.encode(&mut w)?,
            Self::CastAbilitySlotAtPosition(m) => m.encode(&mut w)?,
            Self::CastSpell(m) => m.encode(&mut w)?,
            Self::WorldEntryPrepare(m) => m.encode(&mut w)?,
            Self::AchievementList(m) => m.encode(&mut w)?,
            Self::AchievementUpdate(m) => m.encode(&mut w)?,
            Self::ItemCreatedFloater(m) => m.encode(&mut w)?,
            Self::RequestActionSetChanges(m) => m.encode(&mut w)?,
            Self::ActionSetCacheClear(m) => m.encode(&mut w)?,
            Self::ActivateUnitNoSpell(m) => m.encode(&mut w)?,
            Self::BankQuickMoveRequest(m) => m.encode(&mut w)?,
            Self::FriendshipSetLock(m) => m.encode(&mut w)?,
            Self::BuybackItemAdded(m) => m.encode(&mut w)?,
            Self::VendorBuyback(m) => m.encode(&mut w)?,
            Self::BuybackItemList(m) => m.encode(&mut w)?,
            Self::BuybackItemRemoved(m) => m.encode(&mut w)?,
            Self::VendorBuy(m) => m.encode(&mut w)?,
            Self::LogoutRequest(m) => m.encode(&mut w)?,
            Self::LogoutConfirm(m) => m.encode(&mut w)?,
            Self::DuelCancelWarning(m) => m.encode(&mut w)?,
            Self::StunBreakoutInput(m) => m.encode(&mut w)?,
            Self::StunBreakoutDirection(m) => m.encode(&mut w)?,
            Self::ChallengeActionRequest(m) => m.encode(&mut w)?,
            Self::ChallengeEventNotify(m) => m.encode(&mut w)?,
            Self::ChallengeStateList(m) => m.encode(&mut w)?,
            Self::SetResidencePrivacy(m) => m.encode(&mut w)?,
            Self::CloseInstanceSettings(m) => m.encode(&mut w)?,
            Self::ClientOptionFlags(m) => m.encode(&mut w)?,
            Self::PublicEventEnd(m) => m.encode(&mut w)?,
            Self::ConvertResource(m) => m.encode(&mut w)?,
            Self::CostumeUpdate(m) => m.encode(&mut w)?,
            Self::CostumeList(m) => m.encode(&mut w)?,
            Self::CharacterCreateResult(m) => m.encode(&mut w)?,
            Self::LootCurrencyNotice(m) => m.encode(&mut w)?,
            Self::Dash(m) => m.encode(&mut w)?,
            Self::ZoneCompletionSnapshot(m) => m.encode(&mut w)?,
            Self::ZoneCompletionUpdate(m) => m.encode(&mut w)?,
            Self::ZoneCompletionJournalUpdate(m) => m.encode(&mut w)?,
            Self::HeldKeyReport(m) => m.encode(&mut w)?,
            Self::TargetPlayerResurrectCast(m) => m.encode(&mut w)?,
            Self::CharacterDeleteResult(m) => m.encode(&mut w)?,
            Self::CharacterDisabled(m) => m.encode(&mut w)?,
            Self::DuelAccept(m) => m.encode(&mut w)?,
            Self::DuelDecline(m) => m.encode(&mut w)?,
            Self::DuelForfeit(m) => m.encode(&mut w)?,
            Self::DuelErrorNotify(m) => m.encode(&mut w)?,
            Self::DuelInitiate(m) => m.encode(&mut w)?,
            Self::ScanBotDismiss(m) => m.encode(&mut w)?,
            Self::WorldSettings(m) => m.encode(&mut w)?,
            Self::WorldLoaded(m) => m.encode(&mut w)?,
            Self::PathNodeActivate(m) => m.encode(&mut w)?,
            Self::PowerMapCollected(m) => m.encode(&mut w)?,
            Self::PowerMapStarted(m) => m.encode(&mut w)?,
            Self::PowerMapEntered(m) => m.encode(&mut w)?,
            Self::PowerMapExited(m) => m.encode(&mut w)?,
            Self::PowerMapFailed(m) => m.encode(&mut w)?,
            Self::PowerMapStartRequest(m) => m.encode(&mut w)?,
            Self::PowerMapWaiting(m) => m.encode(&mut w)?,
            Self::FallReport(m) => m.encode(&mut w)?,
            Self::BelowWorldReport(m) => m.encode(&mut w)?,
            Self::CharacterFlagsUpdate(m) => m.encode(&mut w)?,
            Self::TaxiTravel(m) => m.encode(&mut w)?,
            Self::GenericError(m) => m.encode(&mut w)?,
            Self::HazardNotify(m) => m.encode(&mut w)?,
            Self::HazardStateUpdate(m) => m.encode(&mut w)?,
            Self::HazardRegionMarkersUpdate(m) => m.encode(&mut w)?,
            Self::HousingIdentifiers(m) => m.encode(&mut w)?,
            Self::GenericErrorForUnit(m) => m.encode(&mut w)?,
            Self::ItemAdd(m) => m.encode(&mut w)?,
            Self::PublicEventJoin(m) => m.encode(&mut w)?,
            Self::PublicEventLeave(m) => m.encode(&mut w)?,
            Self::DuelLeftArea(m) => m.encode(&mut w)?,
            Self::CreateOptionList(m) => m.encode(&mut w)?,
            Self::CharacterList(m) => m.encode(&mut w)?,
            Self::LootBindCheck(m) => m.encode(&mut w)?,
            Self::MailDelete(m) => m.encode(&mut w)?,
            Self::MailMarkRead(m) => m.encode(&mut w)?,
            Self::MailPayCod(m) => m.encode(&mut w)?,
            Self::MailReturn(m) => m.encode(&mut w)?,
            Self::MailTakeAll(m) => m.encode(&mut w)?,
            Self::MailTakeAttachment(m) => m.encode(&mut w)?,
            Self::MailTakeMoney(m) => m.encode(&mut w)?,
            Self::MountUnlocked(m) => m.encode(&mut w)?,
            Self::ItemToSupplySatchel(m) => m.encode(&mut w)?,
            Self::PetCustomizationSnapshot(m) => m.encode(&mut w)?,
            Self::PetCustomizationUpdate(m) => m.encode(&mut w)?,
            Self::PublicEventObjectiveSnapshot(m) => m.encode(&mut w)?,
            Self::PublicEventObjectiveStateUpdate(m) => m.encode(&mut w)?,
            Self::PublicEventAuxValueUpdate(m) => m.encode(&mut w)?,
            Self::PublicEventTimerUpdate(m) => m.encode(&mut w)?,
            Self::PublicEventSelfStatsUpdate(m) => m.encode(&mut w)?,
            Self::PublicEventSingleStatUpdate(m) => m.encode(&mut w)?,
            Self::RealmTransfer(m) => m.encode(&mut w)?,
            Self::ItemRemove(m) => m.encode(&mut w)?,
            Self::ItemDeleteRequest(m) => m.encode(&mut w)?,
            Self::AbilityItemRemove(m) => m.encode(&mut w)?,
            Self::CharacterRenameResult(m) => m.encode(&mut w)?,
            Self::VendorRepair(m) => m.encode(&mut w)?,
            Self::CorpseLootInteractRequest(m) => m.encode(&mut w)?,
            Self::LootRequest(m) => m.encode(&mut w)?,
            Self::RespecAmps(m) => m.encode(&mut w)?,
            Self::AmpRespecResult(m) => m.encode(&mut w)?,
            Self::InstanceResetError(m) => m.encode(&mut w)?,
            Self::InstanceResetSingleResult(m) => m.encode(&mut w)?,
            Self::ResurrectRequest(m) => m.encode(&mut w)?,
            Self::CasterResurrectedPlayer(m) => m.encode(&mut w)?,
            Self::KnockdownBreak(m) => m.encode(&mut w)?,
            Self::LootRollChoice(m) => m.encode(&mut w)?,
            Self::ItemSalvageRequest(m) => m.encode(&mut w)?,
            Self::ScanBotAction(m) => m.encode(&mut w)?,
            Self::CharacterSelectFail(m) => m.encode(&mut w)?,
            Self::SelectInstanceSettings(m) => m.encode(&mut w)?,
            Self::InstanceSettingsDialog(m) => m.encode(&mut w)?,
            Self::VendorSell(m) => m.encode(&mut w)?,
            Self::VendorSellJunk(m) => m.encode(&mut w)?,
            Self::MailSend(m) => m.encode(&mut w)?,
            Self::AbilityPoints(m) => m.encode(&mut w)?,
            Self::ActionBarShortcutSet(m) => m.encode(&mut w)?,
            Self::ActionBarShortcutDynamic(m) => m.encode(&mut w)?,
            Self::ActionBarShortcutBar(m) => m.encode(&mut w)?,
            Self::BindPointSet(m) => m.encode(&mut w)?,
            Self::SetIgnoreDuelRequests(m) => m.encode(&mut w)?,
            Self::SetSpec(m) => m.encode(&mut w)?,
            Self::SpecChanged(m) => m.encode(&mut w)?,
            Self::ContextSpellShortcut(m) => m.encode(&mut w)?,
            Self::SetWeaponSheathed(m) => m.encode(&mut w)?,
            Self::TutorialPopup(m) => m.encode(&mut w)?,
            Self::AbilityUpdate(m) => m.encode(&mut w)?,
            Self::ItemSplitRequest(m) => m.encode(&mut w)?,
            Self::ItemStackCount(m) => m.encode(&mut w)?,
            Self::ScanBotSummon(m) => m.encode(&mut w)?,
            Self::ItemMoveRequest(m) => m.encode(&mut w)?,
            Self::ItemFromSupplySatchel(m) => m.encode(&mut w)?,
            Self::TargetUnitChanged(m) => m.encode(&mut w)?,
            Self::TaxiNodeUnlocked(m) => m.encode(&mut w)?,
            Self::TaxiNodesCleared(m) => m.encode(&mut w)?,
            Self::TaxiNodeList(m) => m.encode(&mut w)?,
            Self::UnitTitleUpdate(m) => m.encode(&mut w)?,
            Self::CharacterTitleChange(m) => m.encode(&mut w)?,
            Self::CharacterTitleList(m) => m.encode(&mut w)?,
            Self::P2PTradeAcceptInvite(m) => m.encode(&mut w)?,
            Self::P2PTradeAddItem(m) => m.encode(&mut w)?,
            Self::P2PTradeItemAdded(m) => m.encode(&mut w)?,
            Self::P2PTradeCancel(m) => m.encode(&mut w)?,
            Self::P2PTradeCommitToggle(m) => m.encode(&mut w)?,
            Self::P2PTradeDeclineInvite(m) => m.encode(&mut w)?,
            Self::P2PTradeInitiate(m) => m.encode(&mut w)?,
            Self::P2PTradeInvite(m) => m.encode(&mut w)?,
            Self::P2PTradeRemoveItem(m) => m.encode(&mut w)?,
            Self::P2PTradeItemRemoved(m) => m.encode(&mut w)?,
            Self::P2PTradeResult(m) => m.encode(&mut w)?,
            Self::P2PTradeSetMoney(m) => m.encode(&mut w)?,
            Self::P2PTradeMoneyChange(m) => m.encode(&mut w)?,
            Self::SupplySatchelCount(m) => m.encode(&mut w)?,
            Self::AssignLocalPlayer(m) => m.encode(&mut w)?,
            Self::ActionSet(m) => m.encode(&mut w)?,
            Self::StanceChanged(m) => m.encode(&mut w)?,
            Self::AbilityBook(m) => m.encode(&mut w)?,
            Self::AmpPowerUpdate(m) => m.encode(&mut w)?,
            Self::CommitAmpSpec(m) => m.encode(&mut w)?,
            Self::AmpList(m) => m.encode(&mut w)?,
            Self::ReputationChange(m) => m.encode(&mut w)?,
            Self::ItemDurability(m) => m.encode(&mut w)?,
            Self::PathXp(m) => m.encode(&mut w)?,
            Self::ResurrectOptions(m) => m.encode(&mut w)?,
            Self::ExperienceGained(m) => m.encode(&mut w)?,
            Self::LootVacuumRequest(m) => m.encode(&mut w)?,
            Self::DismountRequest(m) => m.encode(&mut w)?,
            Self::VehicleBoardRequest(m) => m.encode(&mut w)?,
            Self::PlayerControlState(m) => m.encode(&mut w)?,
            Self::MapZoneExploreBitmap(m) => m.encode(&mut w)?,
            Self::ChatChannelAction(m) => m.encode(&mut w)?,
            Self::ChatChannelMemberFlags(m) => m.encode(&mut w)?,
            Self::ChatChannelJoinResult(m) => m.encode(&mut w)?,
            Self::ChatChannelJoined(m) => m.encode(&mut w)?,
            Self::ChatChannelLeft(m) => m.encode(&mut w)?,
            Self::ChatChannelMemberList(m) => m.encode(&mut w)?,
            Self::ChatMessageAccepted(m) => m.encode(&mut w)?,
            Self::ChatSend(m) => m.encode(&mut w)?,
            Self::ChatSystemTextId(m) => m.encode(&mut w)?,
            Self::ChatMessage(m) => m.encode(&mut w)?,
            Self::ChatSystemText(m) => m.encode(&mut w)?,
            Self::ChatResult(m) => m.encode(&mut w)?,
            Self::ChatWhisperSend(m) => m.encode(&mut w)?,
            Self::ChatWhisperFailed(m) => m.encode(&mut w)?,
            Self::ChatZoneChanged(m) => m.encode(&mut w)?,
            Self::CinematicStart(m) => m.encode(&mut w)?,
            Self::CinematicActorAttach(m) => m.encode(&mut w)?,
            Self::CinematicAudioListener(m) => m.encode(&mut w)?,
            Self::CinematicCameraAttach(m) => m.encode(&mut w)?,
            Self::CinematicCameraVector(m) => m.encode(&mut w)?,
            Self::CinematicCameraSpline(m) => m.encode(&mut w)?,
            Self::CinematicCameraTransition(m) => m.encode(&mut w)?,
            Self::CinematicCameraUnit(m) => m.encode(&mut w)?,
            Self::CinematicCamera(m) => m.encode(&mut w)?,
            Self::CinematicWorldInput(m) => m.encode(&mut w)?,
            Self::CinematicFullScreenEffect(m) => m.encode(&mut w)?,
            Self::CinematicClientMissile(m) => m.encode(&mut w)?,
            Self::CinematicVisualEffect(m) => m.encode(&mut w)?,
            Self::CinematicActorDestroy(m) => m.encode(&mut w)?,
            Self::CinematicActorDetach(m) => m.encode(&mut w)?,
            Self::CinematicExitRelease(m) => m.encode(&mut w)?,
            Self::CinematicActorVisibility(m) => m.encode(&mut w)?,
            Self::CinematicGameCameraAngles(m) => m.encode(&mut w)?,
            Self::CinematicHold(m) => m.encode(&mut w)?,
            Self::CinematicFullScreenEffectEnd(m) => m.encode(&mut w)?,
            Self::CinematicClientMissileEnd(m) => m.encode(&mut w)?,
            Self::CinematicVisualEffectEnd(m) => m.encode(&mut w)?,
            Self::CinematicTimelineOffset(m) => m.encode(&mut w)?,
            Self::CinematicScene(m) => m.encode(&mut w)?,
            Self::CinematicActor(m) => m.encode(&mut w)?,
            Self::CinematicStoryPanelHide(m) => m.encode(&mut w)?,
            Self::CinematicText(m) => m.encode(&mut w)?,
            Self::CinematicAmbientEffects(m) => m.encode(&mut w)?,
            Self::CinematicImmediateAngles(m) => m.encode(&mut w)?,
            Self::CinematicEndNow(m) => m.encode(&mut w)?,
            Self::CinematicLetterbox(m) => m.encode(&mut w)?,
            Self::CinematicActorSpline(m) => m.encode(&mut w)?,
            Self::CinematicActorAngle(m) => m.encode(&mut w)?,
            Self::CinematicActorMode(m) => m.encode(&mut w)?,
            Self::CinematicBegin(m) => m.encode(&mut w)?,
            Self::ClaimPendingItemGroup(m) => m.encode(&mut w)?,
            Self::InteractionClose(m) => m.encode(&mut w)?,
            Self::PregameKeepAlive(m) => m.encode(&mut w)?,
            Self::EncryptedEnvelope(m) => m.encode(&mut w)?,
            Self::CombatLog(m) => m.encode(&mut w)?,
            Self::CostumeSaveRequest(m) => m.encode(&mut w)?,
            Self::SetActiveCostumeIndex(m) => m.encode(&mut w)?,
            Self::CostumeSaveResult(m) => m.encode(&mut w)?,
            Self::CostumeItemUnlockSingleResult(m) => m.encode(&mut w)?,
            Self::CostumeUnlockedItemsSnapshot(m) => m.encode(&mut w)?,
            Self::CharacterCreate(m) => m.encode(&mut w)?,
            Self::PlainEnvelope(m) => m.encode(&mut w)?,
            Self::CharacterInitialize(m) => m.encode(&mut w)?,
            Self::RegisterWorldUnit(m) => m.encode(&mut w)?,
            Self::AccountStatus(m) => m.encode(&mut w)?,
            Self::CharacterDelete(m) => m.encode(&mut w)?,
            Self::UnitDestroy(m) => m.encode(&mut w)?,
            Self::DialogOpened(m) => m.encode(&mut w)?,
            Self::DialogStart(m) => m.encode(&mut w)?,
            Self::DialogEnd(m) => m.encode(&mut w)?,
            Self::ServerLuaEvent(m) => m.encode(&mut w)?,
            Self::QuestAbandon(m) => m.encode(&mut w)?,
            Self::QuestAccept(m) => m.encode(&mut w)?,
            Self::QuestState(m) => m.encode(&mut w)?,
            Self::QuestComplete(m) => m.encode(&mut w)?,
            Self::QuestIgnore(m) => m.encode(&mut w)?,
            Self::QuestInit(m) => m.encode(&mut w)?,
            Self::QuestMentioned(m) => m.encode(&mut w)?,
            Self::QuestObjectiveProgress(m) => m.encode(&mut w)?,
            Self::QuestPeriodicReset(m) => m.encode(&mut w)?,
            Self::QuestShareOffer(m) => m.encode(&mut w)?,
            Self::QuestTrack(m) => m.encode(&mut w)?,
            Self::QuestRetry(m) => m.encode(&mut w)?,
            Self::EnterWorldHandoff(m) => m.encode(&mut w)?,
            Self::Emote(m) => m.encode(&mut w)?,
            Self::UnitEmote(m) => m.encode(&mut w)?,
            Self::CostumeForgetUnlockedItem(m) => m.encode(&mut w)?,
            Self::WorldEnvelope(m) => m.encode(&mut w)?,
            Self::FriendshipAddByIdentity(m) => m.encode(&mut w)?,
            Self::FriendshipAddByName(m) => m.encode(&mut w)?,
            Self::FriendshipAdded(m) => m.encode(&mut w)?,
            Self::FriendshipInvitesSnapshot(m) => m.encode(&mut w)?,
            Self::FriendshipInviteRemoved(m) => m.encode(&mut w)?,
            Self::FriendshipInviteRespond(m) => m.encode(&mut w)?,
            Self::FriendshipInvitesMarkSeen(m) => m.encode(&mut w)?,
            Self::FriendshipSnapshot(m) => m.encode(&mut w)?,
            Self::FriendshipRemoveByIdentity(m) => m.encode(&mut w)?,
            Self::FriendshipRemoveByName(m) => m.encode(&mut w)?,
            Self::FriendshipRemoved(m) => m.encode(&mut w)?,
            Self::FriendshipResult(m) => m.encode(&mut w)?,
            Self::FriendshipOnlineStatusUpdate(m) => m.encode(&mut w)?,
            Self::FortunesFlipCardRequest(m) => m.encode(&mut w)?,
            Self::FortunesCardFlipUpdate(m) => m.encode(&mut w)?,
            Self::FortunesErrorOrStatus(m) => m.encode(&mut w)?,
            Self::FortunesSessionAndDrawResult(m) => m.encode(&mut w)?,
            Self::FortunesLootPoolSnapshot(m) => m.encode(&mut w)?,
            Self::FortunesOpenSessionRequest(m) => m.encode(&mut w)?,
            Self::FortunesSpendCoinRequest(m) => m.encode(&mut w)?,
            Self::RealmRedirect(m) => m.encode(&mut w)?,
            Self::InboundWorldEnvelope(m) => m.encode(&mut w)?,
            Self::RealmBroadcast(m) => m.encode(&mut w)?,
            Self::LoginBlob(m) => m.encode(&mut w)?,
            Self::GroupMemberAdded(m) => m.encode(&mut w)?,
            Self::GroupSetFlags(m) => m.encode(&mut w)?,
            Self::GroupSetMemberFlags(m) => m.encode(&mut w)?,
            Self::GroupFlagsChanged(m) => m.encode(&mut w)?,
            Self::GroupSetInstanceDifficulty(m) => m.encode(&mut w)?,
            Self::GroupInvite(m) => m.encode(&mut w)?,
            Self::GroupInviteResponse(m) => m.encode(&mut w)?,
            Self::GroupInviteResult(m) => m.encode(&mut w)?,
            Self::GroupInvited(m) => m.encode(&mut w)?,
            Self::GroupJoined(m) => m.encode(&mut w)?,
            Self::GroupKick(m) => m.encode(&mut w)?,
            Self::GroupLeave(m) => m.encode(&mut w)?,
            Self::GroupLeft(m) => m.encode(&mut w)?,
            Self::GroupSetLootRules(m) => m.encode(&mut w)?,
            Self::GroupLootRulesChanged(m) => m.encode(&mut w)?,
            Self::GroupSetTargetMarker(m) => m.encode(&mut w)?,
            Self::GroupMemberFlagsChanged(m) => m.encode(&mut w)?,
            Self::GroupActionResult(m) => m.encode(&mut w)?,
            Self::GroupPromote(m) => m.encode(&mut w)?,
            Self::GroupLeaderChanged(m) => m.encode(&mut w)?,
            Self::GroupReadyCheckStart(m) => m.encode(&mut w)?,
            Self::GroupReadyCheckStarted(m) => m.encode(&mut w)?,
            Self::GroupMemberRemoved(m) => m.encode(&mut w)?,
            Self::GroupTargetMarkerSet(m) => m.encode(&mut w)?,
            Self::QuestShareResponse(m) => m.encode(&mut w)?,
            Self::QuestShare(m) => m.encode(&mut w)?,
            Self::QuestShareResult(m) => m.encode(&mut w)?,
            Self::GroupMemberStats(m) => m.encode(&mut w)?,
            Self::GroupMemberPlace(m) => m.encode(&mut w)?,
            Self::GroupMemberPositions(m) => m.encode(&mut w)?,
            Self::AbilityButton(m) => m.encode(&mut w)?,
            Self::HousingPlacedResidences(m) => m.encode(&mut w)?,
            Self::HousingDecorRecords(m) => m.encode(&mut w)?,
            Self::HousingResidenceRecords(m) => m.encode(&mut w)?,
            Self::HousingPlotRecords(m) => m.encode(&mut w)?,
            Self::HousingDecorPropTransform(m) => m.encode(&mut w)?,
            Self::DepositDecorItem(m) => m.encode(&mut w)?,
            Self::RequestCommunityRemoveResidence(m) => m.encode(&mut w)?,
            Self::CrateAllDecor(m) => m.encode(&mut w)?,
            Self::HousingUnsent04ED(m) => m.encode(&mut w)?,
            Self::DonateDecorToCommunity(m) => m.encode(&mut w)?,
            Self::HousingHarvestItemsSent(m) => m.encode(&mut w)?,
            Self::HousingNeighborhoodName(m) => m.encode(&mut w)?,
            Self::HousingUnsent0504(m) => m.encode(&mut w)?,
            Self::HousingNeighborhoodRecords(m) => m.encode(&mut w)?,
            Self::HousingNeighborRecords(m) => m.encode(&mut w)?,
            Self::HousingPlugCatalog(m) => m.encode(&mut w)?,
            Self::ModifyResidenceDecor(m) => m.encode(&mut w)?,
            Self::UpdateHousingDecor(m) => m.encode(&mut w)?,
            Self::UpdateInteriorWallpaper(m) => m.encode(&mut w)?,
            Self::SetResidenceOptions(m) => m.encode(&mut w)?,
            Self::UpdateHousingPlug(m) => m.encode(&mut w)?,
            Self::InviteHousingNeighbor(m) => m.encode(&mut w)?,
            Self::AnswerNeighborInvite(m) => m.encode(&mut w)?,
            Self::HousingNeighborInvite(m) => m.encode(&mut w)?,
            Self::EvictHousingNeighbor(m) => m.encode(&mut w)?,
            Self::HousingNeighborEntry0516(m) => m.encode(&mut w)?,
            Self::SetNeighborPermission(m) => m.encode(&mut w)?,
            Self::HousingNeighborUpdate(m) => m.encode(&mut w)?,
            Self::HousingPlotDecorCrated(m) => m.encode(&mut w)?,
            Self::HousingUnsent0522(m) => m.encode(&mut w)?,
            Self::HousingUnsent0523(m) => m.encode(&mut w)?,
            Self::RequestPlugCatalog(m) => m.encode(&mut w)?,
            Self::HousingCommunitySearchRecords(m) => m.encode(&mut w)?,
            Self::HousingResidenceSearchRecords(m) => m.encode(&mut w)?,
            Self::RenameResidence(m) => m.encode(&mut w)?,
            Self::RequestHousingPlacedResidences(m) => m.encode(&mut w)?,
            Self::RequestCommunityPlacement(m) => m.encode(&mut w)?,
            Self::RequestRandomCommunityList(m) => m.encode(&mut w)?,
            Self::RequestRandomResidenceList(m) => m.encode(&mut w)?,
            Self::RequestReturnHome(m) => m.encode(&mut w)?,
            Self::HousingUnnamed052F(m) => m.encode(&mut w)?,
            Self::VisitHousingResidence(m) => m.encode(&mut w)?,
            Self::HousingResidencePrivilege(m) => m.encode(&mut w)?,
            Self::HousingResult(m) => m.encode(&mut w)?,
            Self::SetCommunityPrivacy(m) => m.encode(&mut w)?,
            Self::BindHousingDecorUnit(m) => m.encode(&mut w)?,
            Self::HousingPlotPresentationUpdate(m) => m.encode(&mut w)?,
            Self::SetResidenceEditMode(m) => m.encode(&mut w)?,
            Self::InspectUnitRequest(m) => m.encode(&mut w)?,
            Self::InspectUnitResponse(m) => m.encode(&mut w)?,
            Self::ItemFlags(m) => m.encode(&mut w)?,
            Self::ItemSwap(m) => m.encode(&mut w)?,
            Self::ItemMove(m) => m.encode(&mut w)?,
            Self::ItemOperationError(m) => m.encode(&mut w)?,
            Self::ItemInstanceData(m) => m.encode(&mut w)?,
            Self::ItemMultipliers(m) => m.encode(&mut w)?,
            Self::ItemSlotValues(m) => m.encode(&mut w)?,
            Self::InputKeySetRequest(m) => m.encode(&mut w)?,
            Self::LeavePendingRemovalInstance(m) => m.encode(&mut w)?,
            Self::SessionAuth(m) => m.encode(&mut w)?,
            Self::LoginFlag(m) => m.encode(&mut w)?,
            Self::LoginRequest(m) => m.encode(&mut w)?,
            Self::LeaveWorld(m) => m.encode(&mut w)?,
            Self::CharacterInfoRequest(m) => m.encode(&mut w)?,
            Self::CharacterNameReply(m) => m.encode(&mut w)?,
            Self::CharacterInfoReply(m) => m.encode(&mut w)?,
            Self::MailActionResult(m) => m.encode(&mut w)?,
            Self::MailList(m) => m.encode(&mut w)?,
            Self::MailRemoved(m) => m.encode(&mut w)?,
            Self::MailAttachmentTaken(m) => m.encode(&mut w)?,
            Self::MatchingRoleCheckResponse(m) => m.encode(&mut w)?,
            Self::LeaveAllQueues(m) => m.encode(&mut w)?,
            Self::LeaveQueue(m) => m.encode(&mut w)?,
            Self::LeaveQueueAsGroup(m) => m.encode(&mut w)?,
            Self::MatchReadyCancel(m) => m.encode(&mut w)?,
            Self::MatchFinished(m) => m.encode(&mut w)?,
            Self::MatchEntered(m) => m.encode(&mut w)?,
            Self::MatchExited(m) => m.encode(&mut w)?,
            Self::MatchReadyInProgress(m) => m.encode(&mut w)?,
            Self::MatchJoined(m) => m.encode(&mut w)?,
            Self::MatchReadyResponse(m) => m.encode(&mut w)?,
            Self::MatchReady(m) => m.encode(&mut w)?,
            Self::PendingMemberUpdate(m) => m.encode(&mut w)?,
            Self::LookForMatchReplacements(m) => m.encode(&mut w)?,
            Self::LeaveGame(m) => m.encode(&mut w)?,
            Self::MatchLeft(m) => m.encode(&mut w)?,
            Self::QueueJoined(m) => m.encode(&mut w)?,
            Self::QueueResult(m) => m.encode(&mut w)?,
            Self::QueueState(m) => m.encode(&mut w)?,
            Self::QueueForMatch(m) => m.encode(&mut w)?,
            Self::RoleCheckStarted(m) => m.encode(&mut w)?,
            Self::MatchLookingForReplacements(m) => m.encode(&mut w)?,
            Self::QueuePartyForMatch(m) => m.encode(&mut w)?,
            Self::QueueRandomMatch(m) => m.encode(&mut w)?,
            Self::QueueRandomPartyMatch(m) => m.encode(&mut w)?,
            Self::StopLookingForMatchReplacements(m) => m.encode(&mut w)?,
            Self::MatchStoppedLookingForReplacements(m) => m.encode(&mut w)?,
            Self::TransferIntoMatch(m) => m.encode(&mut w)?,
            Self::MovementControlMode(m) => m.encode(&mut w)?,
            Self::ControlAck(m) => m.encode(&mut w)?,
            Self::SetControlledUnit(m) => m.encode(&mut w)?,
            Self::ClientUnitCommands(m) => m.encode(&mut w)?,
            Self::UnitCommands(m) => m.encode(&mut w)?,
            Self::ControlRevoked(m) => m.encode(&mut w)?,
            Self::ZoneChanged(m) => m.encode(&mut w)?,
            Self::ClientOptionValue(m) => m.encode(&mut w)?,
            Self::LoginFailure(m) => m.encode(&mut w)?,
            Self::DisabledGameplaySystems(m) => m.encode(&mut w)?,
            Self::PrerequisiteFailure(m) => m.encode(&mut w)?,
            Self::ExperimentationOpen(m) => m.encode(&mut w)?,
            Self::ScanBotState(m) => m.encode(&mut w)?,
            Self::ExperimentationSolved(m) => m.encode(&mut w)?,
            Self::SettlerBuildResult(m) => m.encode(&mut w)?,
            Self::SettlerDepotOpen(m) => m.encode(&mut w)?,
            Self::SettlerHubStatus(m) => m.encode(&mut w)?,
            Self::SettlerHubReward(m) => m.encode(&mut w)?,
            Self::SettlerBuildTier(m) => m.encode(&mut w)?,
            Self::SettlerGroupStatus(m) => m.encode(&mut w)?,
            Self::SettlerImprovementUsed(m) => m.encode(&mut w)?,
            Self::SettlerInfrastructureComplete(m) => m.encode(&mut w)?,
            Self::SettlerInfrastructureUpdate(m) => m.encode(&mut w)?,
            Self::SettlerInfrastructureStarted(m) => m.encode(&mut w)?,
            Self::SoldierBuildOpen(m) => m.encode(&mut w)?,
            Self::SoldierOrdersText(m) => m.encode(&mut w)?,
            Self::SoldierHoldoutUnitAdd(m) => m.encode(&mut w)?,
            Self::SoldierHoldoutNextWave(m) => m.encode(&mut w)?,
            Self::SoldierHoldoutUnitRemove(m) => m.encode(&mut w)?,
            Self::SoldierHoldoutStatus(m) => m.encode(&mut w)?,
            Self::SoldierHoldoutEnd(m) => m.encode(&mut w)?,
            Self::SoldierBuildRequest(m) => m.encode(&mut w)?,
            Self::SoldierWhackAMoleBurrows(m) => m.encode(&mut w)?,
            Self::SoldierHoldoutDeath(m) => m.encode(&mut w)?,
            Self::SoldierBuildCredits(m) => m.encode(&mut w)?,
            Self::SoldierTowerBuilt(m) => m.encode(&mut w)?,
            Self::CancelPendingWorldRemoval0687(m) => m.encode(&mut w)?,
            Self::CancelPendingWorldRemoval0688(m) => m.encode(&mut w)?,
            Self::PendingWorldRemovalWarning(m) => m.encode(&mut w)?,
            Self::ActionBarUnitPetCommand(m) => m.encode(&mut w)?,
            Self::ScanBotName(m) => m.encode(&mut w)?,
            Self::PetFlairUnlocked(m) => m.encode(&mut w)?,
            Self::PetSetStance(m) => m.encode(&mut w)?,
            Self::PetStanceChanged(m) => m.encode(&mut w)?,
            Self::PlayedTimeRequest(m) => m.encode(&mut w)?,
            Self::PlayedTimeResponse(m) => m.encode(&mut w)?,
            Self::PathChangeRequest(m) => m.encode(&mut w)?,
            Self::PathChangeResult(m) => m.encode(&mut w)?,
            Self::PathRefresh(m) => m.encode(&mut w)?,
            Self::PathEpisodeSnapshot(m) => m.encode(&mut w)?,
            Self::ScavengerClueUnitRemove(m) => m.encode(&mut w)?,
            Self::ScavengerClueRemove(m) => m.encode(&mut w)?,
            Self::ScavengerClueLocation(m) => m.encode(&mut w)?,
            Self::ScavengerClueUnits(m) => m.encode(&mut w)?,
            Self::PathMissionsUnlocked(m) => m.encode(&mut w)?,
            Self::PathMissionUpdate(m) => m.encode(&mut w)?,
            Self::PathInitialization(m) => m.encode(&mut w)?,
            Self::PathUnlockRequest(m) => m.encode(&mut w)?,
            Self::PathUnlockResult(m) => m.encode(&mut w)?,
            Self::PathSetCurrentEpisode(m) => m.encode(&mut w)?,
            Self::PTRCharacterCopy(m) => m.encode(&mut w)?,
            Self::PTRCharacterCopyQueued(m) => m.encode(&mut w)?,
            Self::PublicEventCastVote(m) => m.encode(&mut w)?,
            Self::PublicEventVoteStart(m) => m.encode(&mut w)?,
            Self::PublicEventVoteEnd(m) => m.encode(&mut w)?,
            Self::PublicEventVoteSync(m) => m.encode(&mut w)?,
            Self::PublicEventVoteTallied(m) => m.encode(&mut w)?,
            Self::QueueFinished(m) => m.encode(&mut w)?,
            Self::QueueStatus(m) => m.encode(&mut w)?,
            Self::RandomRollRequest(m) => m.encode(&mut w)?,
            Self::RandomRollResult(m) => m.encode(&mut w)?,
            Self::CinematicCameraVectorReport(m) => m.encode(&mut w)?,
            Self::CinematicCameraSplineReport(m) => m.encode(&mut w)?,
            Self::CinematicCameraUnitReport(m) => m.encode(&mut w)?,
            Self::CinematicState(m) => m.encode(&mut w)?,
            Self::CinematicWhiteOutFinished(m) => m.encode(&mut w)?,
            Self::LocalizedFloater(m) => m.encode(&mut w)?,
            Self::CommunicatorText(m) => m.encode(&mut w)?,
            Self::UnitSay(m) => m.encode(&mut w)?,
            Self::UnitDialogBlocked(m) => m.encode(&mut w)?,
            Self::CommunicatorMessage(m) => m.encode(&mut w)?,
            Self::StoryPanelById(m) => m.encode(&mut w)?,
            Self::StoryPanelText(m) => m.encode(&mut w)?,
            Self::UnitYell(m) => m.encode(&mut w)?,
            Self::RealmList(m) => m.encode(&mut w)?,
            Self::RealmTransferResult(m) => m.encode(&mut w)?,
            Self::PetDespawned(m) => m.encode(&mut w)?,
            Self::CharacterRename(m) => m.encode(&mut w)?,
            Self::SetCharacterTitle(m) => m.encode(&mut w)?,
            Self::ClaimDailyLoginRewards(m) => m.encode(&mut w)?,
            Self::OpenFortunesWorldNotify(m) => m.encode(&mut w)?,
            Self::ClaimPremiumLockboxKey(m) => m.encode(&mut w)?,
            Self::RealmJoinRedirect(m) => m.encode(&mut w)?,
            Self::RealmListRefreshRequest(m) => m.encode(&mut w)?,
            Self::ResetInstancesSlashRequest(m) => m.encode(&mut w)?,
            Self::RewardTrackEntryUpdate(m) => m.encode(&mut w)?,
            Self::ClaimRewardTrackPoint(m) => m.encode(&mut w)?,
            Self::ChooseActiveRewardTrack(m) => m.encode(&mut w)?,
            Self::RewardTracksSnapshot(m) => m.encode(&mut w)?,
            Self::RewardTrackProgressUpdate(m) => m.encode(&mut w)?,
            Self::CharacterSelect(m) => m.encode(&mut w)?,
            Self::SelectRealm(m) => m.encode(&mut w)?,
            Self::CharacterListRequest(m) => m.encode(&mut w)?,
            Self::SetInteraction(m) => m.encode(&mut w)?,
            Self::PetSetFlairInSlot(m) => m.encode(&mut w)?,
            Self::LootList(m) => m.encode(&mut w)?,
            Self::SpellGo(m) => m.encode(&mut w)?,
            Self::SpellEffectRemoved(m) => m.encode(&mut w)?,
            Self::SpellReflectedDamage(m) => m.encode(&mut w)?,
            Self::PlayerEffectRemoved(m) => m.encode(&mut w)?,
            Self::SpellEffectDamageList(m) => m.encode(&mut w)?,
            Self::SpellFinishWithReason(m) => m.encode(&mut w)?,
            Self::SpellFailed(m) => m.encode(&mut w)?,
            Self::SpellTargetResults(m) => m.encode(&mut w)?,
            Self::SpellCastResult(m) => m.encode(&mut w)?,
            Self::SpellStartOwn(m) => m.encode(&mut w)?,
            Self::SpellFinish(m) => m.encode(&mut w)?,
            Self::SpellStart(m) => m.encode(&mut w)?,
            Self::CancelCast(m) => m.encode(&mut w)?,
            Self::CancelBuff(m) => m.encode(&mut w)?,
            Self::SpellCooldown(m) => m.encode(&mut w)?,
            Self::SpellCooldownsCleared(m) => m.encode(&mut w)?,
            Self::SpellTargetDurationReset(m) => m.encode(&mut w)?,
            Self::SpellTargetStacks(m) => m.encode(&mut w)?,
            Self::SpellTargetsRemoved(m) => m.encode(&mut w)?,
            Self::SpellEffectDuration(m) => m.encode(&mut w)?,
            Self::SpellTargetStackRemoved(m) => m.encode(&mut w)?,
            Self::SpellThresholdClear(m) => m.encode(&mut w)?,
            Self::SpellThresholdCancel(m) => m.encode(&mut w)?,
            Self::SpellThresholdStart(m) => m.encode(&mut w)?,
            Self::SpellThresholdUpdate(m) => m.encode(&mut w)?,
            Self::SpellTargetAdded(m) => m.encode(&mut w)?,
            Self::SpellTargetEffectsExpired(m) => m.encode(&mut w)?,
            Self::StorefrontGiftOffer(m) => m.encode(&mut w)?,
            Self::StorefrontPurchaseOffer(m) => m.encode(&mut w)?,
            Self::StorefrontCatalogRequest(m) => m.encode(&mut w)?,
            Self::StorefrontHistoryRequest(m) => m.encode(&mut w)?,
            Self::ReportBug(m) => m.encode(&mut w)?,
            Self::SupportStuck(m) => m.encode(&mut w)?,
            Self::TakeAccountItem(m) => m.encode(&mut w)?,
            Self::TaxiLanding(m) => m.encode(&mut w)?,
            Self::ServerTimeOfDay(m) => m.encode(&mut w)?,
            Self::CraftingAdditive(m) => m.encode(&mut w)?,
            Self::ProfessionModifiers(m) => m.encode(&mut w)?,
            Self::CraftingAbandon(m) => m.encode(&mut w)?,
            Self::TradeskillPickTalent(m) => m.encode(&mut w)?,
            Self::CraftingCompleteCircuit(m) => m.encode(&mut w)?,
            Self::CraftingComplete(m) => m.encode(&mut w)?,
            Self::CraftingCraftItemCatalyst(m) => m.encode(&mut w)?,
            Self::CraftingCraftItem(m) => m.encode(&mut w)?,
            Self::CraftingFinish(m) => m.encode(&mut w)?,
            Self::CraftingCurrentCraft(m) => m.encode(&mut w)?,
            Self::ProfessionsLoad(m) => m.encode(&mut w)?,
            Self::TradeskillLearn(m) => m.encode(&mut w)?,
            Self::TradeskillResetTalents(m) => m.encode(&mut w)?,
            Self::RuneSlotAdd(m) => m.encode(&mut w)?,
            Self::RuneSlotClear(m) => m.encode(&mut w)?,
            Self::RuneInstall(m) => m.encode(&mut w)?,
            Self::RuneSlotReroll(m) => m.encode(&mut w)?,
            Self::TradeskillSigilResult(m) => m.encode(&mut w)?,
            Self::SchematicRemoveLearned(m) => m.encode(&mut w)?,
            Self::SchematicAddLearned(m) => m.encode(&mut w)?,
            Self::ProfessionUpdate(m) => m.encode(&mut w)?,
            Self::TradeskillRelearnCooldown(m) => m.encode(&mut w)?,
            Self::RealmTransferDestinations(m) => m.encode(&mut w)?,
            Self::VehiclePassengerAdded(m) => m.encode(&mut w)?,
            Self::PlayUnitVoiceSound(m) => m.encode(&mut w)?,
            Self::UnitAware(m) => m.encode(&mut w)?,
            Self::UnitCCStateSet(m) => m.encode(&mut w)?,
            Self::UnitCCStateRemove(m) => m.encode(&mut w)?,
            Self::UnitDisplayFlags(m) => m.encode(&mut w)?,
            Self::UnitDeathState(m) => m.encode(&mut w)?,
            Self::DuelAccepted(m) => m.encode(&mut w)?,
            Self::DuelFinished(m) => m.encode(&mut w)?,
            Self::DuelBegin(m) => m.encode(&mut w)?,
            Self::DuelRequest(m) => m.encode(&mut w)?,
            Self::UnitEvaded(m) => m.encode(&mut w)?,
            Self::UnitCombatState(m) => m.encode(&mut w)?,
            Self::UnitMountLink(m) => m.encode(&mut w)?,
            Self::LootOwnerCleared(m) => m.encode(&mut w)?,
            Self::LootRollChoiceNotice(m) => m.encode(&mut w)?,
            Self::LootRollResult(m) => m.encode(&mut w)?,
            Self::UnitDestroyedByEvent(m) => m.encode(&mut w)?,
            Self::LootItemNotice(m) => m.encode(&mut w)?,
            Self::UnitScanCreatureInfo(m) => m.encode(&mut w)?,
            Self::UnitScanState(m) => m.encode(&mut w)?,
            Self::UnitScanSpecimenSurvey(m) => m.encode(&mut w)?,
            Self::UnitScanFieldStudy(m) => m.encode(&mut w)?,
            Self::UnitSettlerImprovementInfo(m) => m.encode(&mut w)?,
            Self::SettlerHubValues(m) => m.encode(&mut w)?,
            Self::UnitPath(m) => m.encode(&mut w)?,
            Self::VehiclePassengerRemoved(m) => m.encode(&mut w)?,
            Self::UnitIndexedValue(m) => m.encode(&mut w)?,
            Self::UnitStealth(m) => m.encode(&mut w)?,
            Self::UnitUnaware(m) => m.encode(&mut w)?,
            Self::UnitModelUpdate(m) => m.encode(&mut w)?,
            Self::UnitTargetThreat(m) => m.encode(&mut w)?,
            Self::TargetThreatList(m) => m.encode(&mut w)?,
            Self::UnitThreatEntry(m) => m.encode(&mut w)?,
            Self::VendorItems(m) => m.encode(&mut w)?,
            Self::CostumeUnlockItemFromInventory(m) => m.encode(&mut w)?,
            Self::AbilityCharges(m) => m.encode(&mut w)?,
            Self::PlayerCounterUpdate(m) => m.encode(&mut w)?,
            Self::RewardProperties(m) => m.encode(&mut w)?,
            Self::PlayerHealth(m) => m.encode(&mut w)?,
            Self::UnitItemVisuals(m) => m.encode(&mut w)?,
            Self::UnitAffiliationUpdate(m) => m.encode(&mut w)?,
            Self::UnitStatFloat(m) => m.encode(&mut w)?,
            Self::UnitHealth(m) => m.encode(&mut w)?,
            Self::UnitStatInteger(m) => m.encode(&mut w)?,
            Self::UnitProperties(m) => m.encode(&mut w)?,
            Self::UnitPostureStateUpdate(m) => m.encode(&mut w)?,
            Self::UnitStatMax(m) => m.encode(&mut w)?,
            Self::ItemUseRequest(m) => m.encode(&mut w)?,
            Self::AccountCurrencyList(m) => m.encode(&mut w)?,
            Self::AccountCurrencyUpdate(m) => m.encode(&mut w)?,
            Self::AccountItemList(m) => m.encode(&mut w)?,
            Self::DailyLoginRewardState(m) => m.encode(&mut w)?,
            Self::AccountOperationResults(m) => m.encode(&mut w)?,
            Self::AccountEntitlementUpdate(m) => m.encode(&mut w)?,
            Self::AccountItemAdd(m) => m.encode(&mut w)?,
            Self::AccountPendingItemAdd(m) => m.encode(&mut w)?,
            Self::AccountPendingItemsClear(m) => m.encode(&mut w)?,
            Self::AccountPendingItemsList(m) => m.encode(&mut w)?,
            Self::AccountItemRemove(m) => m.encode(&mut w)?,
            Self::AccountPendingItemGroupRemove(m) => m.encode(&mut w)?,
            Self::AccountTier(m) => m.encode(&mut w)?,
            Self::StoreCatalogReady(m) => m.encode(&mut w)?,
            Self::StoreCatalogHeader(m) => m.encode(&mut w)?,
            Self::StoreCatalogUpdated(m) => m.encode(&mut w)?,
            Self::StoreCatalogOffers(m) => m.encode(&mut w)?,
            Self::StorePurchaseOfferResult(m) => m.encode(&mut w)?,
            Self::StoreGiftOfferResult(m) => m.encode(&mut w)?,
            Self::StorePurchaseHistory(m) => m.encode(&mut w)?,
            Self::MovementSendIntervalUpdate(m) => m.encode(&mut w)?,
            Self::CancelCommodityOrder(m) => m.encode(&mut w)?,
            Self::CancelItemAuction(m) => m.encode(&mut w)?,
            Self::ChallengeSharedPrompt(m) => m.encode(&mut w)?,
            Self::ChallengeShareTimedOut(m) => m.encode(&mut w)?,
            Self::LootMasterAssign(m) => m.encode(&mut w)?,
            Self::ItemCharges(m) => m.encode(&mut w)?,
            Self::HideInstanceGameModeDialog(m) => m.encode(&mut w)?,
            Self::ElderPointsLimitReached(m) => m.encode(&mut w)?,
            Self::CountdownTimer(m) => m.encode(&mut w)?,
            Self::GalacticArchiveReset(m) => m.encode(&mut w)?,
            Self::GalacticArchiveUnlockRequest(m) => m.encode(&mut w)?,
            Self::GalacticArchiveArticleUpdate(m) => m.encode(&mut w)?,
            Self::GalacticArchiveSetViewed(m) => m.encode(&mut w)?,
            Self::ShowGuildHolomark(m) => m.encode(&mut w)?,
            Self::SetPlayerPreferenceOption(m) => m.encode(&mut w)?,
            Self::QuestObjectiveLocationUpdate(m) => m.encode(&mut w)?,
            Self::PublicEventLiveStatsUpdate(m) => m.encode(&mut w)?,
            Self::PublicEventLocationUpdate(m) => m.encode(&mut w)?,
            Self::PublicEventObjectiveSecondaryUpdate(m) => m.encode(&mut w)?,
            Self::PublicEventObjectiveRegionUpdate(m) => m.encode(&mut w)?,
            Self::PublicEventTeamChange(m) => m.encode(&mut w)?,
            Self::PveRatingUpdate(m) => m.encode(&mut w)?,
            Self::PvpFlagCooldownClear(m) => m.encode(&mut w)?,
            Self::PvpFlagCooldownSet(m) => m.encode(&mut w)?,
            Self::PvpRatingSnapshot(m) => m.encode(&mut w)?,
            Self::RapidTransportRequest(m) => m.encode(&mut w)?,
            Self::CommitCharacterCustomization(m) => m.encode(&mut w)?,
            Self::RepairItemCompleted(m) => m.encode(&mut w)?,
            Self::ResetSingleInstance(m) => m.encode(&mut w)?,
            Self::ShowInstanceRestrictedDialog(m) => m.encode(&mut w)?,
            Self::SetClassInnateAbilityIndex(m) => m.encode(&mut w)?,
            Self::PlayerPhaseMasks(m) => m.encode(&mut w)?,
            Self::QuestWorldStateUpdate(m) => m.encode(&mut w)?,
            Self::TogglePvpFlags(m) => m.encode(&mut w)?,
            Self::PlayAlertSound(m) => m.encode(&mut w)?,
            Self::ActivateToggledSpell(m) => m.encode(&mut w)?,
            Self::Sprint(m) => m.encode(&mut w)?,
            Self::UnitTaggedByMe(m) => m.encode(&mut w)?,
            Self::ElderPointsGained(m) => m.encode(&mut w)?,
            Self::VanityPetUnlocked(m) => m.encode(&mut w)?,
            Self::PlayerPrimeLevels(m) => m.encode(&mut w)?,
            Self::ChatChannelJoinRequest(m) => m.encode(&mut w)?,
            Self::ChatChannelKick(m) => m.encode(&mut w)?,
            Self::ChatChannelLeave(m) => m.encode(&mut w)?,
            Self::ChatChannelSetModerator(m) => m.encode(&mut w)?,
            Self::ChatChannelSetMute(m) => m.encode(&mut w)?,
            Self::ChatChannelPassOwner(m) => m.encode(&mut w)?,
            Self::ChatChannelSetPassword(m) => m.encode(&mut w)?,
            Self::ChatChannelRequestMembers(m) => m.encode(&mut w)?,
            Self::PetFlairCleared(m) => m.encode(&mut w)?,
            Self::ClientEventTelemetry(m) => m.encode(&mut w)?,
            Self::ClientDiagnosticReport(m) => m.encode(&mut w)?,
            Self::ClientRenderProfilerStats(m) => m.encode(&mut w)?,
            Self::NetworkBandwidthStats(m) => m.encode(&mut w)?,
            Self::ClientFramePerformanceStats(m) => m.encode(&mut w)?,
            Self::SetClientOptionFlags(m) => m.encode(&mut w)?,
            Self::SetCombatLogDisableFlags(m) => m.encode(&mut w)?,
            Self::CommodityOrderFilledPartial(m) => m.encode(&mut w)?,
            Self::CommodityOrderRemoved(m) => m.encode(&mut w)?,
            Self::CommodityInfoResults(m) => m.encode(&mut w)?,
            Self::CommunityRenameResult(m) => m.encode(&mut w)?,
            Self::ContractGoodQualityChanged(m) => m.encode(&mut w)?,
            Self::CostumeItemUnlockBatchResult(m) => m.encode(&mut w)?,
            Self::UnitVisualEffects(m) => m.encode(&mut w)?,
            Self::UnitVisualEffect(m) => m.encode(&mut w)?,
            Self::UnitVisualGroup(m) => m.encode(&mut w)?,
            Self::CancelCREDDOrder(m) => m.encode(&mut w)?,
            Self::RequestCREDDExchangeInfo(m) => m.encode(&mut w)?,
            Self::CustomerSurveyRequest(m) => m.encode(&mut w)?,
            Self::CustomerSurveySendResult(m) => m.encode(&mut w)?,
            Self::FriendshipAccountAddByEmail(m) => m.encode(&mut w)?,
            Self::FriendshipAccountAddByUpgrade(m) => m.encode(&mut w)?,
            Self::FriendshipAccountCharacterOnlineUpdate(m) => m.encode(&mut w)?,
            Self::FriendshipAccountCharacterOffline(m) => m.encode(&mut w)?,
            Self::FriendshipSetPublicDisplayName(m) => m.encode(&mut w)?,
            Self::FriendshipAccountDisplayNameUpdate(m) => m.encode(&mut w)?,
            Self::FriendshipAccountSetPrivateData(m) => m.encode(&mut w)?,
            Self::FriendshipSetIgnoreStrangerInvites(m) => m.encode(&mut w)?,
            Self::FriendshipAccountInvitesSnapshot(m) => m.encode(&mut w)?,
            Self::FriendshipAccountInviteRemoved(m) => m.encode(&mut w)?,
            Self::FriendshipAccountInviteRespond(m) => m.encode(&mut w)?,
            Self::FriendshipAccountInviteMarkSeen(m) => m.encode(&mut w)?,
            Self::FriendshipAccountFriendsSnapshot(m) => m.encode(&mut w)?,
            Self::FriendshipAccountLocationUpdate(m) => m.encode(&mut w)?,
            Self::FriendshipAccountPersonalFlagsUpdate(m) => m.encode(&mut w)?,
            Self::FriendshipAccountPersonalStatusSnapshot(m) => m.encode(&mut w)?,
            Self::FriendshipSetAccountPresenceState(m) => m.encode(&mut w)?,
            Self::FriendshipAccountPresenceUpdate(m) => m.encode(&mut w)?,
            Self::FriendshipSetPublicNote(m) => m.encode(&mut w)?,
            Self::FriendshipAccountPublicNoteUpdate(m) => m.encode(&mut w)?,
            Self::FriendshipAccountPrivateNoteUpdate(m) => m.encode(&mut w)?,
            Self::FriendshipAccountRemove(m) => m.encode(&mut w)?,
            Self::FriendshipAccountRemoved(m) => m.encode(&mut w)?,
            Self::FriendshipAccountLastOnlineUpdate(m) => m.encode(&mut w)?,
            Self::FriendshipAccountCharacterLevelUpdate(m) => m.encode(&mut w)?,
            Self::FriendshipSetAutoResponseMessages(m) => m.encode(&mut w)?,
            Self::FriendshipGetLocationsRequest(m) => m.encode(&mut w)?,
            Self::FriendshipLocationsResponse(m) => m.encode(&mut w)?,
            Self::FriendshipCharacterLevelUpdate(m) => m.encode(&mut w)?,
            Self::FriendshipSetNoteByIdentity(m) => m.encode(&mut w)?,
            Self::FriendshipSetNoteByName(m) => m.encode(&mut w)?,
            Self::FriendshipNoteUpdated(m) => m.encode(&mut w)?,
            Self::FriendshipTypeUpdated(m) => m.encode(&mut w)?,
            Self::ServerConsoleCommand(m) => m.encode(&mut w)?,
            Self::RequestCommodityInfo(m) => m.encode(&mut w)?,
            Self::RequestCREDDHistory(m) => m.encode(&mut w)?,
            Self::RequestOwnedCommodityOrders(m) => m.encode(&mut w)?,
            Self::RequestOwnedItemAuctions(m) => m.encode(&mut w)?,
            Self::GiftPendingItemGroupToAccount(m) => m.encode(&mut w)?,
            Self::GiftPendingItemGroupToCharacter(m) => m.encode(&mut w)?,
            Self::ConfirmPartialUnlockRequest(m) => m.encode(&mut w)?,
            Self::GroupGotoInstance(m) => m.encode(&mut w)?,
            Self::GroupInstanceDifficultyChanged(m) => m.encode(&mut w)?,
            Self::GroupJoinRequest(m) => m.encode(&mut w)?,
            Self::GroupJoinRequested(m) => m.encode(&mut w)?,
            Self::GroupLeaderPhaseChanged(m) => m.encode(&mut w)?,
            Self::GroupMemberMatchPenalties(m) => m.encode(&mut w)?,
            Self::GroupMentorAreaDialogClosed(m) => m.encode(&mut w)?,
            Self::GroupCancelMentoring(m) => m.encode(&mut w)?,
            Self::GroupAcceptMentoring(m) => m.encode(&mut w)?,
            Self::GroupReferral(m) => m.encode(&mut w)?,
            Self::GroupRequestResponse(m) => m.encode(&mut w)?,
            Self::GroupRequestResult(m) => m.encode(&mut w)?,
            Self::GroupSetMemberOrder(m) => m.encode(&mut w)?,
            Self::GroupMaxSizeChanged(m) => m.encode(&mut w)?,
            Self::GroupSwapMemberOrder(m) => m.encode(&mut w)?,
            Self::GroupMemberPrimeLevels(m) => m.encode(&mut w)?,
            Self::GuildBankItemAdded(m) => m.encode(&mut w)?,
            Self::GuildBankItemRemoved(m) => m.encode(&mut w)?,
            Self::GuildBankMoveItem(m) => m.encode(&mut w)?,
            Self::GuildBankTransferItem(m) => m.encode(&mut w)?,
            Self::GuildBankItemStackUpdate(m) => m.encode(&mut w)?,
            Self::GuildBankOpenTab(m) => m.encode(&mut w)?,
            Self::GuildBankTabCountUpdate(m) => m.encode(&mut w)?,
            Self::GuildBankTabNamesUpdate(m) => m.encode(&mut w)?,
            Self::GuildBankTabSnapshot(m) => m.encode(&mut w)?,
            Self::GuildClassificationUpdate(m) => m.encode(&mut w)?,
            Self::GuildCreate(m) => m.encode(&mut w)?,
            Self::GuildEventLogAdded(m) => m.encode(&mut w)?,
            Self::GuildEventLogList(m) => m.encode(&mut w)?,
            Self::GuildEventLogRemoved(m) => m.encode(&mut w)?,
            Self::GuildFlagsUpdate(m) => m.encode(&mut w)?,
            Self::GuildCurrencyAndInfluenceUpdate(m) => m.encode(&mut w)?,
            Self::GuildInfoMessageUpdate(m) => m.encode(&mut w)?,
            Self::GuildInviteRespond(m) => m.encode(&mut w)?,
            Self::GuildInviteNotify(m) => m.encode(&mut w)?,
            Self::GuildJoined(m) => m.encode(&mut w)?,
            Self::GuildLeft(m) => m.encode(&mut w)?,
            Self::GuildSnapshot(m) => m.encode(&mut w)?,
            Self::GuildRecruitmentAvailabilityUpdate(m) => m.encode(&mut w)?,
            Self::GuildRosterBatch(m) => m.encode(&mut w)?,
            Self::GuildBankWithdrawUpdate(m) => m.encode(&mut w)?,
            Self::GuildMemberRemoved(m) => m.encode(&mut w)?,
            Self::GuildMemberUpdated(m) => m.encode(&mut w)?,
            Self::GuildMessageOfTheDayUpdate(m) => m.encode(&mut w)?,
            Self::GuildModifyStandard(m) => m.encode(&mut w)?,
            Self::GuildBankTransferMoney(m) => m.encode(&mut w)?,
            Self::GuildNameplateChange(m) => m.encode(&mut w)?,
            Self::UnitGuildNameplateChanged(m) => m.encode(&mut w)?,
            Self::GuildRenamed(m) => m.encode(&mut w)?,
            Self::GuildOperation(m) => m.encode(&mut w)?,
            Self::GuildActivatePerk(m) => m.encode(&mut w)?,
            Self::GuildRenameBankTab(m) => m.encode(&mut w)?,
            Self::GuildPerkActivated(m) => m.encode(&mut w)?,
            Self::GuildPerkDeactivated(m) => m.encode(&mut w)?,
            Self::GuildPerkUnlocked(m) => m.encode(&mut w)?,
            Self::GuildPvpStatsUpdate(m) => m.encode(&mut w)?,
            Self::GuildQueueStateChanged(m) => m.encode(&mut w)?,
            Self::GuildRanksUpdate(m) => m.encode(&mut w)?,
            Self::GuildResult(m) => m.encode(&mut w)?,
            Self::GuildBankResult(m) => m.encode(&mut w)?,
            Self::GuildSetStandard(m) => m.encode(&mut w)?,
            Self::GuildStandardChanged(m) => m.encode(&mut w)?,
            Self::UnitGuildMembershipsUpdate(m) => m.encode(&mut w)?,
            Self::ICCommJoinChannelRequest(m) => m.encode(&mut w)?,
            Self::ICCommJoinResult(m) => m.encode(&mut w)?,
            Self::ICCommChannelJoined(m) => m.encode(&mut w)?,
            Self::ICCommLeaveChannel(m) => m.encode(&mut w)?,
            Self::ICCommChannelLeft(m) => m.encode(&mut w)?,
            Self::ICCommSendMessage(m) => m.encode(&mut w)?,
            Self::ICCommSendMessageResult(m) => m.encode(&mut w)?,
            Self::ICCommThrottledNotify(m) => m.encode(&mut w)?,
            Self::ICCommChannelMessage(m) => m.encode(&mut w)?,
            Self::InstanceSetBusy(m) => m.encode(&mut w)?,
            Self::PlaceItemAuctionBid(m) => m.encode(&mut w)?,
            Self::ItemAuctionBidPosted(m) => m.encode(&mut w)?,
            Self::ItemAuctionBidResult(m) => m.encode(&mut w)?,
            Self::ItemAuctionExpired(m) => m.encode(&mut w)?,
            Self::ItemAuctionOutbid(m) => m.encode(&mut w)?,
            Self::ItemAuctionSearchResults(m) => m.encode(&mut w)?,
            Self::ItemAuctionWon(m) => m.encode(&mut w)?,
            Self::ItemAuctionCancelResult(m) => m.encode(&mut w)?,
            Self::MailItemDeprecationAlert(m) => m.encode(&mut w)?,
            Self::KeyBindingSetData(m) => m.encode(&mut w)?,
            Self::SetCurrentInputKeySet(m) => m.encode(&mut w)?,
            Self::PveLeaderboardData(m) => m.encode(&mut w)?,
            Self::PvpLeaderboardData(m) => m.encode(&mut w)?,
            Self::EldanForgeRequest(m) => m.encode(&mut w)?,
            Self::MatchingRatedPvpState(m) => m.encode(&mut w)?,
            Self::MatchingEligibilityUpdate(m) => m.encode(&mut w)?,
            Self::MatchVoteKickInitiate(m) => m.encode(&mut w)?,
            Self::MatchVoteSurrenderInitiate(m) => m.encode(&mut w)?,
            Self::MatchingPenaltyUpdate(m) => m.encode(&mut w)?,
            Self::PvpDeathmatchPoolUpdate(m) => m.encode(&mut w)?,
            Self::MatchingPvpInactivityAlert(m) => m.encode(&mut w)?,
            Self::PvpKillNotification(m) => m.encode(&mut w)?,
            Self::PvpMatchStateInit(m) => m.encode(&mut w)?,
            Self::PvpMatchFinished(m) => m.encode(&mut w)?,
            Self::PvpMatchStateUpdate(m) => m.encode(&mut w)?,
            Self::PvpRatingUpdate(m) => m.encode(&mut w)?,
            Self::PvpMatchTeamInfo(m) => m.encode(&mut w)?,
            Self::MatchRoleCheckMemberNotice(m) => m.encode(&mut w)?,
            Self::MatchQueueDebugDump(m) => m.encode(&mut w)?,
            Self::MatchVoteKickCanceled(m) => m.encode(&mut w)?,
            Self::MatchVoteKickFailed(m) => m.encode(&mut w)?,
            Self::MatchVoteKickBegin(m) => m.encode(&mut w)?,
            Self::MatchVoteKickResult(m) => m.encode(&mut w)?,
            Self::MatchCastVoteKick(m) => m.encode(&mut w)?,
            Self::MatchVoteKickSucceeded(m) => m.encode(&mut w)?,
            Self::MatchVoteSurrenderEnd(m) => m.encode(&mut w)?,
            Self::MatchVoteSurrenderBegin(m) => m.encode(&mut w)?,
            Self::MatchVoteSurrenderResult(m) => m.encode(&mut w)?,
            Self::MatchCastVoteSurrender(m) => m.encode(&mut w)?,
            Self::MatchingAverageWaitTimeUpdate(m) => m.encode(&mut w)?,
            Self::OwnedCommodityOrders(m) => m.encode(&mut w)?,
            Self::OwnedItemAuctions(m) => m.encode(&mut w)?,
            Self::PetCustomizationFailed(m) => m.encode(&mut w)?,
            Self::ReportPlayerSpamOrAbuse(m) => m.encode(&mut w)?,
            Self::SubmitSupportTicket(m) => m.encode(&mut w)?,
            Self::PostCommodityOrder(m) => m.encode(&mut w)?,
            Self::PostCommodityOrderResult(m) => m.encode(&mut w)?,
            Self::PostItemAuction(m) => m.encode(&mut w)?,
            Self::PostItemAuctionResult(m) => m.encode(&mut w)?,
            Self::PrimalMatrixStateUpdate(m) => m.encode(&mut w)?,
            Self::InitiatePTRCharacterCopyInWorld(m) => m.encode(&mut w)?,
            Self::PublicEventBombDropped(m) => m.encode(&mut w)?,
            Self::PublicEventBombStatus(m) => m.encode(&mut w)?,
            Self::PublicEventObjectiveStartNotify(m) => m.encode(&mut w)?,
            Self::PublicEventRequestScoreboard(m) => m.encode(&mut w)?,
            Self::ActivePublicEventState(m) => m.encode(&mut w)?,
            Self::RaidInfoRequest(m) => m.encode(&mut w)?,
            Self::RaidInfoResponse(m) => m.encode(&mut w)?,
            Self::GenericMapNodeState(m) => m.encode(&mut w)?,
            Self::GenericMapNodeSelect(m) => m.encode(&mut w)?,
            Self::GenericMapShow(m) => m.encode(&mut w)?,
            Self::StoryPanelDialogHide(m) => m.encode(&mut w)?,
            Self::RealmFirstAchievementAnnounce(m) => m.encode(&mut w)?,
            Self::RealmMessages(m) => m.encode(&mut w)?,
            Self::RedeemCREDD(m) => m.encode(&mut w)?,
            Self::VisualEffectsEnd(m) => m.encode(&mut w)?,
            Self::VisualEffectEnd(m) => m.encode(&mut w)?,
            Self::UnitVisualEffectsEnd(m) => m.encode(&mut w)?,
            Self::RenameCommunity(m) => m.encode(&mut w)?,
            Self::PvpLeaderboardRequest(m) => m.encode(&mut w)?,
            Self::PveLeaderboardRequest(m) => m.encode(&mut w)?,
            Self::PlayerLevelUpBroadcastRequest(m) => m.encode(&mut w)?,
            Self::ReturnPendingGift(m) => m.encode(&mut w)?,
            Self::RewardRotationGrantRemove(m) => m.encode(&mut w)?,
            Self::RewardRotationGrantsSnapshot(m) => m.encode(&mut w)?,
            Self::RewardRotationGrantUpdate(m) => m.encode(&mut w)?,
            Self::RewardRotationsUpdate(m) => m.encode(&mut w)?,
            Self::RewardRotationGrantAdd(m) => m.encode(&mut w)?,
            Self::RequestRewardRotationUpdate(m) => m.encode(&mut w)?,
            Self::RequestItemAuctions(m) => m.encode(&mut w)?,
            Self::DestinationArrowUpdate(m) => m.encode(&mut w)?,
            Self::SpellInteractionResult(m) => m.encode(&mut w)?,
            Self::SplineCreate(m) => m.encode(&mut w)?,
            Self::SplineCloneOffset(m) => m.encode(&mut w)?,
            Self::SplineDestroy(m) => m.encode(&mut w)?,
            Self::SplineKeepAliveQuery(m) => m.encode(&mut w)?,
            Self::SteamAuthSessionTicket(m) => m.encode(&mut w)?,
            Self::StorefrontCompleteOrderVirtualCurrencyPackage(m) => m.encode(&mut w)?,
            Self::StorefrontPurchaseVirtualCurrencyPackage(m) => m.encode(&mut w)?,
            Self::SummonVanityPet(m) => m.encode(&mut w)?,
            Self::SubmitSuggestion(m) => m.encode(&mut w)?,
            Self::WorldSessionResetTrigger(m) => m.encode(&mut w)?,
            Self::MapTrackedUnitDisable(m) => m.encode(&mut w)?,
            Self::MapTrackedUnitUpdate(m) => m.encode(&mut w)?,
            Self::UnitTetherAnchor(m) => m.encode(&mut w)?,
            Self::PlayerModifierRemove(m) => m.encode(&mut w)?,
            Self::UnitMiniMapMarkerChanged(m) => m.encode(&mut w)?,
            Self::LootItemLootable(m) => m.encode(&mut w)?,
            Self::UnitVisibility(m) => m.encode(&mut w)?,
            Self::PublicEventUnitSnapshot(m) => m.encode(&mut w)?,
            Self::PublicEventUnitDelta(m) => m.encode(&mut w)?,
            Self::UnitPvpFlagsUpdate(m) => m.encode(&mut w)?,
            Self::UnitLinkTargetUpdate(m) => m.encode(&mut w)?,
            Self::PlayerModifierSet(m) => m.encode(&mut w)?,
            Self::CharacterEntitlementUpdate(m) => m.encode(&mut w)?,
            Self::UnitExperienceGainList(m) => m.encode(&mut w)?,
            Self::UnitIdListUpdate(m) => m.encode(&mut w)?,
            Self::UnitGroupChanged(m) => m.encode(&mut w)?,
            Self::UnitAuxiliaryValueUpdate(m) => m.encode(&mut w)?,
            Self::UnitTaggerUpdate(m) => m.encode(&mut w)?,
            Self::UnitHealthCeiling(m) => m.encode(&mut w)?,
            Self::UnitHealthFloor(m) => m.encode(&mut w)?,
            Self::SpellCastWithServiceToken(m) => m.encode(&mut w)?,
            Self::WarPartyBossTokensUpdate(m) => m.encode(&mut w)?,
            Self::WarPartyMatchResults(m) => m.encode(&mut w)?,
            Self::WarPartyListBossTokensRequest(m) => m.encode(&mut w)?,
            Self::WarplotBattleStateUpdate(m) => m.encode(&mut w)?,
            Self::WhoRequest(m) => m.encode(&mut w)?,
            Self::WhoResponse(m) => m.encode(&mut w)?,
            Self::ZoneMapUpdateHexGroup(m) => m.encode(&mut w)?,
            Self::AccountEntitlements(m) => m.encode(&mut w)?,
            Self::AccountItemCooldowns(m) => m.encode(&mut w)?,
            Self::AccountWeeklyOmnibits(m) => m.encode(&mut w)?,
            Self::AccountPrivilegeRestrictionUpdate(m) => m.encode(&mut w)?,
            Self::AccountSupportTicketResult(m) => m.encode(&mut w)?,
            Self::AccountItemCooldownUpdate(m) => m.encode(&mut w)?,
            Self::AccountPendingItemRemove(m) => m.encode(&mut w)?,
            Self::AccountWalletUpdate(m) => m.encode(&mut w)?,
            Self::CharacterGenericUnlockList(m) => m.encode(&mut w)?,
            Self::CharacterGenericUnlockAdded(m) => m.encode(&mut w)?,
            Self::AccountGenericUnlockAdded(m) => m.encode(&mut w)?,
            Self::AccountGenericUnlockSnapshot(m) => m.encode(&mut w)?,
            Self::GenericUnlockResult(m) => m.encode(&mut w)?,
            Self::StoreError(m) => m.encode(&mut w)?,
            Self::StoreCompleteOrderVirtualCurrencyPackageResult(m) => m.encode(&mut w)?,
            Self::StorePurchaseVirtualCurrencyPackageResult(m) => m.encode(&mut w)?,
        }
        Ok(w.into_bytes())
    }

    pub fn encode_frame(&self) -> Result<Vec<u8>, EncodeError> {
        frame::frame_bytes(self.opcode(), &self.encode_payload()?)
    }
}

impl From<Ping> for AnyMessage {
    fn from(m: Ping) -> Self {
        Self::Ping(m)
    }
}

impl From<Pong> for AnyMessage {
    fn from(m: Pong) -> Self {
        Self::Pong(m)
    }
}

impl From<NoOp> for AnyMessage {
    fn from(m: NoOp) -> Self {
        Self::NoOp(m)
    }
}

impl From<ServerHello> for AnyMessage {
    fn from(m: ServerHello) -> Self {
        Self::ServerHello(m)
    }
}

impl From<MaxCharacterLevelAchieved> for AnyMessage {
    fn from(m: MaxCharacterLevelAchieved) -> Self {
        Self::MaxCharacterLevelAchieved(m)
    }
}

impl From<WorldEntered> for AnyMessage {
    fn from(m: WorldEntered) -> Self {
        Self::WorldEntered(m)
    }
}

impl From<PetSpawned> for AnyMessage {
    fn from(m: PetSpawned) -> Self {
        Self::PetSpawned(m)
    }
}

impl From<ActionBarPetCommand> for AnyMessage {
    fn from(m: ActionBarPetCommand) -> Self {
        Self::ActionBarPetCommand(m)
    }
}

impl From<InboundPregameEnvelope> for AnyMessage {
    fn from(m: InboundPregameEnvelope) -> Self {
        Self::InboundPregameEnvelope(m)
    }
}

impl From<ItemTraders> for AnyMessage {
    fn from(m: ItemTraders) -> Self {
        Self::ItemTraders(m)
    }
}

impl From<LogoutUpdate> for AnyMessage {
    fn from(m: LogoutUpdate) -> Self {
        Self::LogoutUpdate(m)
    }
}

impl From<CastIndexedAction> for AnyMessage {
    fn from(m: CastIndexedAction) -> Self {
        Self::CastIndexedAction(m)
    }
}

impl From<ActivateTarget> for AnyMessage {
    fn from(m: ActivateTarget) -> Self {
        Self::ActivateTarget(m)
    }
}

impl From<ActivateUnit> for AnyMessage {
    fn from(m: ActivateUnit) -> Self {
        Self::ActivateUnit(m)
    }
}

impl From<CastTableSpell> for AnyMessage {
    fn from(m: CastTableSpell) -> Self {
        Self::CastTableSpell(m)
    }
}

impl From<CastAbilitySlot> for AnyMessage {
    fn from(m: CastAbilitySlot) -> Self {
        Self::CastAbilitySlot(m)
    }
}

impl From<CastAbilitySlotAtPosition> for AnyMessage {
    fn from(m: CastAbilitySlotAtPosition) -> Self {
        Self::CastAbilitySlotAtPosition(m)
    }
}

impl From<CastSpell> for AnyMessage {
    fn from(m: CastSpell) -> Self {
        Self::CastSpell(m)
    }
}

impl From<WorldEntryPrepare> for AnyMessage {
    fn from(m: WorldEntryPrepare) -> Self {
        Self::WorldEntryPrepare(m)
    }
}

impl From<AchievementList> for AnyMessage {
    fn from(m: AchievementList) -> Self {
        Self::AchievementList(m)
    }
}

impl From<AchievementUpdate> for AnyMessage {
    fn from(m: AchievementUpdate) -> Self {
        Self::AchievementUpdate(m)
    }
}

impl From<ItemCreatedFloater> for AnyMessage {
    fn from(m: ItemCreatedFloater) -> Self {
        Self::ItemCreatedFloater(m)
    }
}

impl From<RequestActionSetChanges> for AnyMessage {
    fn from(m: RequestActionSetChanges) -> Self {
        Self::RequestActionSetChanges(m)
    }
}

impl From<ActionSetCacheClear> for AnyMessage {
    fn from(m: ActionSetCacheClear) -> Self {
        Self::ActionSetCacheClear(m)
    }
}

impl From<ActivateUnitNoSpell> for AnyMessage {
    fn from(m: ActivateUnitNoSpell) -> Self {
        Self::ActivateUnitNoSpell(m)
    }
}

impl From<BankQuickMoveRequest> for AnyMessage {
    fn from(m: BankQuickMoveRequest) -> Self {
        Self::BankQuickMoveRequest(m)
    }
}

impl From<FriendshipSetLock> for AnyMessage {
    fn from(m: FriendshipSetLock) -> Self {
        Self::FriendshipSetLock(m)
    }
}

impl From<BuybackItemAdded> for AnyMessage {
    fn from(m: BuybackItemAdded) -> Self {
        Self::BuybackItemAdded(m)
    }
}

impl From<VendorBuyback> for AnyMessage {
    fn from(m: VendorBuyback) -> Self {
        Self::VendorBuyback(m)
    }
}

impl From<BuybackItemList> for AnyMessage {
    fn from(m: BuybackItemList) -> Self {
        Self::BuybackItemList(m)
    }
}

impl From<BuybackItemRemoved> for AnyMessage {
    fn from(m: BuybackItemRemoved) -> Self {
        Self::BuybackItemRemoved(m)
    }
}

impl From<VendorBuy> for AnyMessage {
    fn from(m: VendorBuy) -> Self {
        Self::VendorBuy(m)
    }
}

impl From<LogoutRequest> for AnyMessage {
    fn from(m: LogoutRequest) -> Self {
        Self::LogoutRequest(m)
    }
}

impl From<LogoutConfirm> for AnyMessage {
    fn from(m: LogoutConfirm) -> Self {
        Self::LogoutConfirm(m)
    }
}

impl From<DuelCancelWarning> for AnyMessage {
    fn from(m: DuelCancelWarning) -> Self {
        Self::DuelCancelWarning(m)
    }
}

impl From<StunBreakoutInput> for AnyMessage {
    fn from(m: StunBreakoutInput) -> Self {
        Self::StunBreakoutInput(m)
    }
}

impl From<StunBreakoutDirection> for AnyMessage {
    fn from(m: StunBreakoutDirection) -> Self {
        Self::StunBreakoutDirection(m)
    }
}

impl From<ChallengeActionRequest> for AnyMessage {
    fn from(m: ChallengeActionRequest) -> Self {
        Self::ChallengeActionRequest(m)
    }
}

impl From<ChallengeEventNotify> for AnyMessage {
    fn from(m: ChallengeEventNotify) -> Self {
        Self::ChallengeEventNotify(m)
    }
}

impl From<ChallengeStateList> for AnyMessage {
    fn from(m: ChallengeStateList) -> Self {
        Self::ChallengeStateList(m)
    }
}

impl From<SetResidencePrivacy> for AnyMessage {
    fn from(m: SetResidencePrivacy) -> Self {
        Self::SetResidencePrivacy(m)
    }
}

impl From<CloseInstanceSettings> for AnyMessage {
    fn from(m: CloseInstanceSettings) -> Self {
        Self::CloseInstanceSettings(m)
    }
}

impl From<ClientOptionFlags> for AnyMessage {
    fn from(m: ClientOptionFlags) -> Self {
        Self::ClientOptionFlags(m)
    }
}

impl From<PublicEventEnd> for AnyMessage {
    fn from(m: PublicEventEnd) -> Self {
        Self::PublicEventEnd(m)
    }
}

impl From<ConvertResource> for AnyMessage {
    fn from(m: ConvertResource) -> Self {
        Self::ConvertResource(m)
    }
}

impl From<CostumeUpdate> for AnyMessage {
    fn from(m: CostumeUpdate) -> Self {
        Self::CostumeUpdate(m)
    }
}

impl From<CostumeList> for AnyMessage {
    fn from(m: CostumeList) -> Self {
        Self::CostumeList(m)
    }
}

impl From<CharacterCreateResult> for AnyMessage {
    fn from(m: CharacterCreateResult) -> Self {
        Self::CharacterCreateResult(m)
    }
}

impl From<LootCurrencyNotice> for AnyMessage {
    fn from(m: LootCurrencyNotice) -> Self {
        Self::LootCurrencyNotice(m)
    }
}

impl From<Dash> for AnyMessage {
    fn from(m: Dash) -> Self {
        Self::Dash(m)
    }
}

impl From<ZoneCompletionSnapshot> for AnyMessage {
    fn from(m: ZoneCompletionSnapshot) -> Self {
        Self::ZoneCompletionSnapshot(m)
    }
}

impl From<ZoneCompletionUpdate> for AnyMessage {
    fn from(m: ZoneCompletionUpdate) -> Self {
        Self::ZoneCompletionUpdate(m)
    }
}

impl From<ZoneCompletionJournalUpdate> for AnyMessage {
    fn from(m: ZoneCompletionJournalUpdate) -> Self {
        Self::ZoneCompletionJournalUpdate(m)
    }
}

impl From<HeldKeyReport> for AnyMessage {
    fn from(m: HeldKeyReport) -> Self {
        Self::HeldKeyReport(m)
    }
}

impl From<TargetPlayerResurrectCast> for AnyMessage {
    fn from(m: TargetPlayerResurrectCast) -> Self {
        Self::TargetPlayerResurrectCast(m)
    }
}

impl From<CharacterDeleteResult> for AnyMessage {
    fn from(m: CharacterDeleteResult) -> Self {
        Self::CharacterDeleteResult(m)
    }
}

impl From<CharacterDisabled> for AnyMessage {
    fn from(m: CharacterDisabled) -> Self {
        Self::CharacterDisabled(m)
    }
}

impl From<DuelAccept> for AnyMessage {
    fn from(m: DuelAccept) -> Self {
        Self::DuelAccept(m)
    }
}

impl From<DuelDecline> for AnyMessage {
    fn from(m: DuelDecline) -> Self {
        Self::DuelDecline(m)
    }
}

impl From<DuelForfeit> for AnyMessage {
    fn from(m: DuelForfeit) -> Self {
        Self::DuelForfeit(m)
    }
}

impl From<DuelErrorNotify> for AnyMessage {
    fn from(m: DuelErrorNotify) -> Self {
        Self::DuelErrorNotify(m)
    }
}

impl From<DuelInitiate> for AnyMessage {
    fn from(m: DuelInitiate) -> Self {
        Self::DuelInitiate(m)
    }
}

impl From<ScanBotDismiss> for AnyMessage {
    fn from(m: ScanBotDismiss) -> Self {
        Self::ScanBotDismiss(m)
    }
}

impl From<WorldSettings> for AnyMessage {
    fn from(m: WorldSettings) -> Self {
        Self::WorldSettings(m)
    }
}

impl From<WorldLoaded> for AnyMessage {
    fn from(m: WorldLoaded) -> Self {
        Self::WorldLoaded(m)
    }
}

impl From<PathNodeActivate> for AnyMessage {
    fn from(m: PathNodeActivate) -> Self {
        Self::PathNodeActivate(m)
    }
}

impl From<PowerMapCollected> for AnyMessage {
    fn from(m: PowerMapCollected) -> Self {
        Self::PowerMapCollected(m)
    }
}

impl From<PowerMapStarted> for AnyMessage {
    fn from(m: PowerMapStarted) -> Self {
        Self::PowerMapStarted(m)
    }
}

impl From<PowerMapEntered> for AnyMessage {
    fn from(m: PowerMapEntered) -> Self {
        Self::PowerMapEntered(m)
    }
}

impl From<PowerMapExited> for AnyMessage {
    fn from(m: PowerMapExited) -> Self {
        Self::PowerMapExited(m)
    }
}

impl From<PowerMapFailed> for AnyMessage {
    fn from(m: PowerMapFailed) -> Self {
        Self::PowerMapFailed(m)
    }
}

impl From<PowerMapStartRequest> for AnyMessage {
    fn from(m: PowerMapStartRequest) -> Self {
        Self::PowerMapStartRequest(m)
    }
}

impl From<PowerMapWaiting> for AnyMessage {
    fn from(m: PowerMapWaiting) -> Self {
        Self::PowerMapWaiting(m)
    }
}

impl From<FallReport> for AnyMessage {
    fn from(m: FallReport) -> Self {
        Self::FallReport(m)
    }
}

impl From<BelowWorldReport> for AnyMessage {
    fn from(m: BelowWorldReport) -> Self {
        Self::BelowWorldReport(m)
    }
}

impl From<CharacterFlagsUpdate> for AnyMessage {
    fn from(m: CharacterFlagsUpdate) -> Self {
        Self::CharacterFlagsUpdate(m)
    }
}

impl From<TaxiTravel> for AnyMessage {
    fn from(m: TaxiTravel) -> Self {
        Self::TaxiTravel(m)
    }
}

impl From<GenericError> for AnyMessage {
    fn from(m: GenericError) -> Self {
        Self::GenericError(m)
    }
}

impl From<HazardNotify> for AnyMessage {
    fn from(m: HazardNotify) -> Self {
        Self::HazardNotify(m)
    }
}

impl From<HazardStateUpdate> for AnyMessage {
    fn from(m: HazardStateUpdate) -> Self {
        Self::HazardStateUpdate(m)
    }
}

impl From<HazardRegionMarkersUpdate> for AnyMessage {
    fn from(m: HazardRegionMarkersUpdate) -> Self {
        Self::HazardRegionMarkersUpdate(m)
    }
}

impl From<HousingIdentifiers> for AnyMessage {
    fn from(m: HousingIdentifiers) -> Self {
        Self::HousingIdentifiers(m)
    }
}

impl From<GenericErrorForUnit> for AnyMessage {
    fn from(m: GenericErrorForUnit) -> Self {
        Self::GenericErrorForUnit(m)
    }
}

impl From<ItemAdd> for AnyMessage {
    fn from(m: ItemAdd) -> Self {
        Self::ItemAdd(m)
    }
}

impl From<PublicEventJoin> for AnyMessage {
    fn from(m: PublicEventJoin) -> Self {
        Self::PublicEventJoin(m)
    }
}

impl From<PublicEventLeave> for AnyMessage {
    fn from(m: PublicEventLeave) -> Self {
        Self::PublicEventLeave(m)
    }
}

impl From<DuelLeftArea> for AnyMessage {
    fn from(m: DuelLeftArea) -> Self {
        Self::DuelLeftArea(m)
    }
}

impl From<CreateOptionList> for AnyMessage {
    fn from(m: CreateOptionList) -> Self {
        Self::CreateOptionList(m)
    }
}

impl From<CharacterList> for AnyMessage {
    fn from(m: CharacterList) -> Self {
        Self::CharacterList(m)
    }
}

impl From<LootBindCheck> for AnyMessage {
    fn from(m: LootBindCheck) -> Self {
        Self::LootBindCheck(m)
    }
}

impl From<MailDelete> for AnyMessage {
    fn from(m: MailDelete) -> Self {
        Self::MailDelete(m)
    }
}

impl From<MailMarkRead> for AnyMessage {
    fn from(m: MailMarkRead) -> Self {
        Self::MailMarkRead(m)
    }
}

impl From<MailPayCod> for AnyMessage {
    fn from(m: MailPayCod) -> Self {
        Self::MailPayCod(m)
    }
}

impl From<MailReturn> for AnyMessage {
    fn from(m: MailReturn) -> Self {
        Self::MailReturn(m)
    }
}

impl From<MailTakeAll> for AnyMessage {
    fn from(m: MailTakeAll) -> Self {
        Self::MailTakeAll(m)
    }
}

impl From<MailTakeAttachment> for AnyMessage {
    fn from(m: MailTakeAttachment) -> Self {
        Self::MailTakeAttachment(m)
    }
}

impl From<MailTakeMoney> for AnyMessage {
    fn from(m: MailTakeMoney) -> Self {
        Self::MailTakeMoney(m)
    }
}

impl From<MountUnlocked> for AnyMessage {
    fn from(m: MountUnlocked) -> Self {
        Self::MountUnlocked(m)
    }
}

impl From<ItemToSupplySatchel> for AnyMessage {
    fn from(m: ItemToSupplySatchel) -> Self {
        Self::ItemToSupplySatchel(m)
    }
}

impl From<PetCustomizationSnapshot> for AnyMessage {
    fn from(m: PetCustomizationSnapshot) -> Self {
        Self::PetCustomizationSnapshot(m)
    }
}

impl From<PetCustomizationUpdate> for AnyMessage {
    fn from(m: PetCustomizationUpdate) -> Self {
        Self::PetCustomizationUpdate(m)
    }
}

impl From<PublicEventObjectiveSnapshot> for AnyMessage {
    fn from(m: PublicEventObjectiveSnapshot) -> Self {
        Self::PublicEventObjectiveSnapshot(m)
    }
}

impl From<PublicEventObjectiveStateUpdate> for AnyMessage {
    fn from(m: PublicEventObjectiveStateUpdate) -> Self {
        Self::PublicEventObjectiveStateUpdate(m)
    }
}

impl From<PublicEventAuxValueUpdate> for AnyMessage {
    fn from(m: PublicEventAuxValueUpdate) -> Self {
        Self::PublicEventAuxValueUpdate(m)
    }
}

impl From<PublicEventTimerUpdate> for AnyMessage {
    fn from(m: PublicEventTimerUpdate) -> Self {
        Self::PublicEventTimerUpdate(m)
    }
}

impl From<PublicEventSelfStatsUpdate> for AnyMessage {
    fn from(m: PublicEventSelfStatsUpdate) -> Self {
        Self::PublicEventSelfStatsUpdate(m)
    }
}

impl From<PublicEventSingleStatUpdate> for AnyMessage {
    fn from(m: PublicEventSingleStatUpdate) -> Self {
        Self::PublicEventSingleStatUpdate(m)
    }
}

impl From<RealmTransfer> for AnyMessage {
    fn from(m: RealmTransfer) -> Self {
        Self::RealmTransfer(m)
    }
}

impl From<ItemRemove> for AnyMessage {
    fn from(m: ItemRemove) -> Self {
        Self::ItemRemove(m)
    }
}

impl From<ItemDeleteRequest> for AnyMessage {
    fn from(m: ItemDeleteRequest) -> Self {
        Self::ItemDeleteRequest(m)
    }
}

impl From<AbilityItemRemove> for AnyMessage {
    fn from(m: AbilityItemRemove) -> Self {
        Self::AbilityItemRemove(m)
    }
}

impl From<CharacterRenameResult> for AnyMessage {
    fn from(m: CharacterRenameResult) -> Self {
        Self::CharacterRenameResult(m)
    }
}

impl From<VendorRepair> for AnyMessage {
    fn from(m: VendorRepair) -> Self {
        Self::VendorRepair(m)
    }
}

impl From<CorpseLootInteractRequest> for AnyMessage {
    fn from(m: CorpseLootInteractRequest) -> Self {
        Self::CorpseLootInteractRequest(m)
    }
}

impl From<LootRequest> for AnyMessage {
    fn from(m: LootRequest) -> Self {
        Self::LootRequest(m)
    }
}

impl From<RespecAmps> for AnyMessage {
    fn from(m: RespecAmps) -> Self {
        Self::RespecAmps(m)
    }
}

impl From<AmpRespecResult> for AnyMessage {
    fn from(m: AmpRespecResult) -> Self {
        Self::AmpRespecResult(m)
    }
}

impl From<InstanceResetError> for AnyMessage {
    fn from(m: InstanceResetError) -> Self {
        Self::InstanceResetError(m)
    }
}

impl From<InstanceResetSingleResult> for AnyMessage {
    fn from(m: InstanceResetSingleResult) -> Self {
        Self::InstanceResetSingleResult(m)
    }
}

impl From<ResurrectRequest> for AnyMessage {
    fn from(m: ResurrectRequest) -> Self {
        Self::ResurrectRequest(m)
    }
}

impl From<CasterResurrectedPlayer> for AnyMessage {
    fn from(m: CasterResurrectedPlayer) -> Self {
        Self::CasterResurrectedPlayer(m)
    }
}

impl From<KnockdownBreak> for AnyMessage {
    fn from(m: KnockdownBreak) -> Self {
        Self::KnockdownBreak(m)
    }
}

impl From<LootRollChoice> for AnyMessage {
    fn from(m: LootRollChoice) -> Self {
        Self::LootRollChoice(m)
    }
}

impl From<ItemSalvageRequest> for AnyMessage {
    fn from(m: ItemSalvageRequest) -> Self {
        Self::ItemSalvageRequest(m)
    }
}

impl From<ScanBotAction> for AnyMessage {
    fn from(m: ScanBotAction) -> Self {
        Self::ScanBotAction(m)
    }
}

impl From<CharacterSelectFail> for AnyMessage {
    fn from(m: CharacterSelectFail) -> Self {
        Self::CharacterSelectFail(m)
    }
}

impl From<SelectInstanceSettings> for AnyMessage {
    fn from(m: SelectInstanceSettings) -> Self {
        Self::SelectInstanceSettings(m)
    }
}

impl From<InstanceSettingsDialog> for AnyMessage {
    fn from(m: InstanceSettingsDialog) -> Self {
        Self::InstanceSettingsDialog(m)
    }
}

impl From<VendorSell> for AnyMessage {
    fn from(m: VendorSell) -> Self {
        Self::VendorSell(m)
    }
}

impl From<VendorSellJunk> for AnyMessage {
    fn from(m: VendorSellJunk) -> Self {
        Self::VendorSellJunk(m)
    }
}

impl From<MailSend> for AnyMessage {
    fn from(m: MailSend) -> Self {
        Self::MailSend(m)
    }
}

impl From<AbilityPoints> for AnyMessage {
    fn from(m: AbilityPoints) -> Self {
        Self::AbilityPoints(m)
    }
}

impl From<ActionBarShortcutSet> for AnyMessage {
    fn from(m: ActionBarShortcutSet) -> Self {
        Self::ActionBarShortcutSet(m)
    }
}

impl From<ActionBarShortcutDynamic> for AnyMessage {
    fn from(m: ActionBarShortcutDynamic) -> Self {
        Self::ActionBarShortcutDynamic(m)
    }
}

impl From<ActionBarShortcutBar> for AnyMessage {
    fn from(m: ActionBarShortcutBar) -> Self {
        Self::ActionBarShortcutBar(m)
    }
}

impl From<BindPointSet> for AnyMessage {
    fn from(m: BindPointSet) -> Self {
        Self::BindPointSet(m)
    }
}

impl From<SetIgnoreDuelRequests> for AnyMessage {
    fn from(m: SetIgnoreDuelRequests) -> Self {
        Self::SetIgnoreDuelRequests(m)
    }
}

impl From<SetSpec> for AnyMessage {
    fn from(m: SetSpec) -> Self {
        Self::SetSpec(m)
    }
}

impl From<SpecChanged> for AnyMessage {
    fn from(m: SpecChanged) -> Self {
        Self::SpecChanged(m)
    }
}

impl From<ContextSpellShortcut> for AnyMessage {
    fn from(m: ContextSpellShortcut) -> Self {
        Self::ContextSpellShortcut(m)
    }
}

impl From<SetWeaponSheathed> for AnyMessage {
    fn from(m: SetWeaponSheathed) -> Self {
        Self::SetWeaponSheathed(m)
    }
}

impl From<TutorialPopup> for AnyMessage {
    fn from(m: TutorialPopup) -> Self {
        Self::TutorialPopup(m)
    }
}

impl From<AbilityUpdate> for AnyMessage {
    fn from(m: AbilityUpdate) -> Self {
        Self::AbilityUpdate(m)
    }
}

impl From<ItemSplitRequest> for AnyMessage {
    fn from(m: ItemSplitRequest) -> Self {
        Self::ItemSplitRequest(m)
    }
}

impl From<ItemStackCount> for AnyMessage {
    fn from(m: ItemStackCount) -> Self {
        Self::ItemStackCount(m)
    }
}

impl From<ScanBotSummon> for AnyMessage {
    fn from(m: ScanBotSummon) -> Self {
        Self::ScanBotSummon(m)
    }
}

impl From<ItemMoveRequest> for AnyMessage {
    fn from(m: ItemMoveRequest) -> Self {
        Self::ItemMoveRequest(m)
    }
}

impl From<ItemFromSupplySatchel> for AnyMessage {
    fn from(m: ItemFromSupplySatchel) -> Self {
        Self::ItemFromSupplySatchel(m)
    }
}

impl From<TargetUnitChanged> for AnyMessage {
    fn from(m: TargetUnitChanged) -> Self {
        Self::TargetUnitChanged(m)
    }
}

impl From<TaxiNodeUnlocked> for AnyMessage {
    fn from(m: TaxiNodeUnlocked) -> Self {
        Self::TaxiNodeUnlocked(m)
    }
}

impl From<TaxiNodesCleared> for AnyMessage {
    fn from(m: TaxiNodesCleared) -> Self {
        Self::TaxiNodesCleared(m)
    }
}

impl From<TaxiNodeList> for AnyMessage {
    fn from(m: TaxiNodeList) -> Self {
        Self::TaxiNodeList(m)
    }
}

impl From<UnitTitleUpdate> for AnyMessage {
    fn from(m: UnitTitleUpdate) -> Self {
        Self::UnitTitleUpdate(m)
    }
}

impl From<CharacterTitleChange> for AnyMessage {
    fn from(m: CharacterTitleChange) -> Self {
        Self::CharacterTitleChange(m)
    }
}

impl From<CharacterTitleList> for AnyMessage {
    fn from(m: CharacterTitleList) -> Self {
        Self::CharacterTitleList(m)
    }
}

impl From<P2PTradeAcceptInvite> for AnyMessage {
    fn from(m: P2PTradeAcceptInvite) -> Self {
        Self::P2PTradeAcceptInvite(m)
    }
}

impl From<P2PTradeAddItem> for AnyMessage {
    fn from(m: P2PTradeAddItem) -> Self {
        Self::P2PTradeAddItem(m)
    }
}

impl From<P2PTradeItemAdded> for AnyMessage {
    fn from(m: P2PTradeItemAdded) -> Self {
        Self::P2PTradeItemAdded(m)
    }
}

impl From<P2PTradeCancel> for AnyMessage {
    fn from(m: P2PTradeCancel) -> Self {
        Self::P2PTradeCancel(m)
    }
}

impl From<P2PTradeCommitToggle> for AnyMessage {
    fn from(m: P2PTradeCommitToggle) -> Self {
        Self::P2PTradeCommitToggle(m)
    }
}

impl From<P2PTradeDeclineInvite> for AnyMessage {
    fn from(m: P2PTradeDeclineInvite) -> Self {
        Self::P2PTradeDeclineInvite(m)
    }
}

impl From<P2PTradeInitiate> for AnyMessage {
    fn from(m: P2PTradeInitiate) -> Self {
        Self::P2PTradeInitiate(m)
    }
}

impl From<P2PTradeInvite> for AnyMessage {
    fn from(m: P2PTradeInvite) -> Self {
        Self::P2PTradeInvite(m)
    }
}

impl From<P2PTradeRemoveItem> for AnyMessage {
    fn from(m: P2PTradeRemoveItem) -> Self {
        Self::P2PTradeRemoveItem(m)
    }
}

impl From<P2PTradeItemRemoved> for AnyMessage {
    fn from(m: P2PTradeItemRemoved) -> Self {
        Self::P2PTradeItemRemoved(m)
    }
}

impl From<P2PTradeResult> for AnyMessage {
    fn from(m: P2PTradeResult) -> Self {
        Self::P2PTradeResult(m)
    }
}

impl From<P2PTradeSetMoney> for AnyMessage {
    fn from(m: P2PTradeSetMoney) -> Self {
        Self::P2PTradeSetMoney(m)
    }
}

impl From<P2PTradeMoneyChange> for AnyMessage {
    fn from(m: P2PTradeMoneyChange) -> Self {
        Self::P2PTradeMoneyChange(m)
    }
}

impl From<SupplySatchelCount> for AnyMessage {
    fn from(m: SupplySatchelCount) -> Self {
        Self::SupplySatchelCount(m)
    }
}

impl From<AssignLocalPlayer> for AnyMessage {
    fn from(m: AssignLocalPlayer) -> Self {
        Self::AssignLocalPlayer(m)
    }
}

impl From<ActionSet> for AnyMessage {
    fn from(m: ActionSet) -> Self {
        Self::ActionSet(m)
    }
}

impl From<StanceChanged> for AnyMessage {
    fn from(m: StanceChanged) -> Self {
        Self::StanceChanged(m)
    }
}

impl From<AbilityBook> for AnyMessage {
    fn from(m: AbilityBook) -> Self {
        Self::AbilityBook(m)
    }
}

impl From<AmpPowerUpdate> for AnyMessage {
    fn from(m: AmpPowerUpdate) -> Self {
        Self::AmpPowerUpdate(m)
    }
}

impl From<CommitAmpSpec> for AnyMessage {
    fn from(m: CommitAmpSpec) -> Self {
        Self::CommitAmpSpec(m)
    }
}

impl From<AmpList> for AnyMessage {
    fn from(m: AmpList) -> Self {
        Self::AmpList(m)
    }
}

impl From<ReputationChange> for AnyMessage {
    fn from(m: ReputationChange) -> Self {
        Self::ReputationChange(m)
    }
}

impl From<ItemDurability> for AnyMessage {
    fn from(m: ItemDurability) -> Self {
        Self::ItemDurability(m)
    }
}

impl From<PathXp> for AnyMessage {
    fn from(m: PathXp) -> Self {
        Self::PathXp(m)
    }
}

impl From<ResurrectOptions> for AnyMessage {
    fn from(m: ResurrectOptions) -> Self {
        Self::ResurrectOptions(m)
    }
}

impl From<ExperienceGained> for AnyMessage {
    fn from(m: ExperienceGained) -> Self {
        Self::ExperienceGained(m)
    }
}

impl From<LootVacuumRequest> for AnyMessage {
    fn from(m: LootVacuumRequest) -> Self {
        Self::LootVacuumRequest(m)
    }
}

impl From<DismountRequest> for AnyMessage {
    fn from(m: DismountRequest) -> Self {
        Self::DismountRequest(m)
    }
}

impl From<VehicleBoardRequest> for AnyMessage {
    fn from(m: VehicleBoardRequest) -> Self {
        Self::VehicleBoardRequest(m)
    }
}

impl From<PlayerControlState> for AnyMessage {
    fn from(m: PlayerControlState) -> Self {
        Self::PlayerControlState(m)
    }
}

impl From<MapZoneExploreBitmap> for AnyMessage {
    fn from(m: MapZoneExploreBitmap) -> Self {
        Self::MapZoneExploreBitmap(m)
    }
}

impl From<ChatChannelAction> for AnyMessage {
    fn from(m: ChatChannelAction) -> Self {
        Self::ChatChannelAction(m)
    }
}

impl From<ChatChannelMemberFlags> for AnyMessage {
    fn from(m: ChatChannelMemberFlags) -> Self {
        Self::ChatChannelMemberFlags(m)
    }
}

impl From<ChatChannelJoinResult> for AnyMessage {
    fn from(m: ChatChannelJoinResult) -> Self {
        Self::ChatChannelJoinResult(m)
    }
}

impl From<ChatChannelJoined> for AnyMessage {
    fn from(m: ChatChannelJoined) -> Self {
        Self::ChatChannelJoined(m)
    }
}

impl From<ChatChannelLeft> for AnyMessage {
    fn from(m: ChatChannelLeft) -> Self {
        Self::ChatChannelLeft(m)
    }
}

impl From<ChatChannelMemberList> for AnyMessage {
    fn from(m: ChatChannelMemberList) -> Self {
        Self::ChatChannelMemberList(m)
    }
}

impl From<ChatMessageAccepted> for AnyMessage {
    fn from(m: ChatMessageAccepted) -> Self {
        Self::ChatMessageAccepted(m)
    }
}

impl From<ChatSend> for AnyMessage {
    fn from(m: ChatSend) -> Self {
        Self::ChatSend(m)
    }
}

impl From<ChatSystemTextId> for AnyMessage {
    fn from(m: ChatSystemTextId) -> Self {
        Self::ChatSystemTextId(m)
    }
}

impl From<ChatMessage> for AnyMessage {
    fn from(m: ChatMessage) -> Self {
        Self::ChatMessage(m)
    }
}

impl From<ChatSystemText> for AnyMessage {
    fn from(m: ChatSystemText) -> Self {
        Self::ChatSystemText(m)
    }
}

impl From<ChatResult> for AnyMessage {
    fn from(m: ChatResult) -> Self {
        Self::ChatResult(m)
    }
}

impl From<ChatWhisperSend> for AnyMessage {
    fn from(m: ChatWhisperSend) -> Self {
        Self::ChatWhisperSend(m)
    }
}

impl From<ChatWhisperFailed> for AnyMessage {
    fn from(m: ChatWhisperFailed) -> Self {
        Self::ChatWhisperFailed(m)
    }
}

impl From<ChatZoneChanged> for AnyMessage {
    fn from(m: ChatZoneChanged) -> Self {
        Self::ChatZoneChanged(m)
    }
}

impl From<CinematicStart> for AnyMessage {
    fn from(m: CinematicStart) -> Self {
        Self::CinematicStart(m)
    }
}

impl From<CinematicActorAttach> for AnyMessage {
    fn from(m: CinematicActorAttach) -> Self {
        Self::CinematicActorAttach(m)
    }
}

impl From<CinematicAudioListener> for AnyMessage {
    fn from(m: CinematicAudioListener) -> Self {
        Self::CinematicAudioListener(m)
    }
}

impl From<CinematicCameraAttach> for AnyMessage {
    fn from(m: CinematicCameraAttach) -> Self {
        Self::CinematicCameraAttach(m)
    }
}

impl From<CinematicCameraVector> for AnyMessage {
    fn from(m: CinematicCameraVector) -> Self {
        Self::CinematicCameraVector(m)
    }
}

impl From<CinematicCameraSpline> for AnyMessage {
    fn from(m: CinematicCameraSpline) -> Self {
        Self::CinematicCameraSpline(m)
    }
}

impl From<CinematicCameraTransition> for AnyMessage {
    fn from(m: CinematicCameraTransition) -> Self {
        Self::CinematicCameraTransition(m)
    }
}

impl From<CinematicCameraUnit> for AnyMessage {
    fn from(m: CinematicCameraUnit) -> Self {
        Self::CinematicCameraUnit(m)
    }
}

impl From<CinematicCamera> for AnyMessage {
    fn from(m: CinematicCamera) -> Self {
        Self::CinematicCamera(m)
    }
}

impl From<CinematicWorldInput> for AnyMessage {
    fn from(m: CinematicWorldInput) -> Self {
        Self::CinematicWorldInput(m)
    }
}

impl From<CinematicFullScreenEffect> for AnyMessage {
    fn from(m: CinematicFullScreenEffect) -> Self {
        Self::CinematicFullScreenEffect(m)
    }
}

impl From<CinematicClientMissile> for AnyMessage {
    fn from(m: CinematicClientMissile) -> Self {
        Self::CinematicClientMissile(m)
    }
}

impl From<CinematicVisualEffect> for AnyMessage {
    fn from(m: CinematicVisualEffect) -> Self {
        Self::CinematicVisualEffect(m)
    }
}

impl From<CinematicActorDestroy> for AnyMessage {
    fn from(m: CinematicActorDestroy) -> Self {
        Self::CinematicActorDestroy(m)
    }
}

impl From<CinematicActorDetach> for AnyMessage {
    fn from(m: CinematicActorDetach) -> Self {
        Self::CinematicActorDetach(m)
    }
}

impl From<CinematicExitRelease> for AnyMessage {
    fn from(m: CinematicExitRelease) -> Self {
        Self::CinematicExitRelease(m)
    }
}

impl From<CinematicActorVisibility> for AnyMessage {
    fn from(m: CinematicActorVisibility) -> Self {
        Self::CinematicActorVisibility(m)
    }
}

impl From<CinematicGameCameraAngles> for AnyMessage {
    fn from(m: CinematicGameCameraAngles) -> Self {
        Self::CinematicGameCameraAngles(m)
    }
}

impl From<CinematicHold> for AnyMessage {
    fn from(m: CinematicHold) -> Self {
        Self::CinematicHold(m)
    }
}

impl From<CinematicFullScreenEffectEnd> for AnyMessage {
    fn from(m: CinematicFullScreenEffectEnd) -> Self {
        Self::CinematicFullScreenEffectEnd(m)
    }
}

impl From<CinematicClientMissileEnd> for AnyMessage {
    fn from(m: CinematicClientMissileEnd) -> Self {
        Self::CinematicClientMissileEnd(m)
    }
}

impl From<CinematicVisualEffectEnd> for AnyMessage {
    fn from(m: CinematicVisualEffectEnd) -> Self {
        Self::CinematicVisualEffectEnd(m)
    }
}

impl From<CinematicTimelineOffset> for AnyMessage {
    fn from(m: CinematicTimelineOffset) -> Self {
        Self::CinematicTimelineOffset(m)
    }
}

impl From<CinematicScene> for AnyMessage {
    fn from(m: CinematicScene) -> Self {
        Self::CinematicScene(m)
    }
}

impl From<CinematicActor> for AnyMessage {
    fn from(m: CinematicActor) -> Self {
        Self::CinematicActor(m)
    }
}

impl From<CinematicStoryPanelHide> for AnyMessage {
    fn from(m: CinematicStoryPanelHide) -> Self {
        Self::CinematicStoryPanelHide(m)
    }
}

impl From<CinematicText> for AnyMessage {
    fn from(m: CinematicText) -> Self {
        Self::CinematicText(m)
    }
}

impl From<CinematicAmbientEffects> for AnyMessage {
    fn from(m: CinematicAmbientEffects) -> Self {
        Self::CinematicAmbientEffects(m)
    }
}

impl From<CinematicImmediateAngles> for AnyMessage {
    fn from(m: CinematicImmediateAngles) -> Self {
        Self::CinematicImmediateAngles(m)
    }
}

impl From<CinematicEndNow> for AnyMessage {
    fn from(m: CinematicEndNow) -> Self {
        Self::CinematicEndNow(m)
    }
}

impl From<CinematicLetterbox> for AnyMessage {
    fn from(m: CinematicLetterbox) -> Self {
        Self::CinematicLetterbox(m)
    }
}

impl From<CinematicActorSpline> for AnyMessage {
    fn from(m: CinematicActorSpline) -> Self {
        Self::CinematicActorSpline(m)
    }
}

impl From<CinematicActorAngle> for AnyMessage {
    fn from(m: CinematicActorAngle) -> Self {
        Self::CinematicActorAngle(m)
    }
}

impl From<CinematicActorMode> for AnyMessage {
    fn from(m: CinematicActorMode) -> Self {
        Self::CinematicActorMode(m)
    }
}

impl From<CinematicBegin> for AnyMessage {
    fn from(m: CinematicBegin) -> Self {
        Self::CinematicBegin(m)
    }
}

impl From<ClaimPendingItemGroup> for AnyMessage {
    fn from(m: ClaimPendingItemGroup) -> Self {
        Self::ClaimPendingItemGroup(m)
    }
}

impl From<InteractionClose> for AnyMessage {
    fn from(m: InteractionClose) -> Self {
        Self::InteractionClose(m)
    }
}

impl From<PregameKeepAlive> for AnyMessage {
    fn from(m: PregameKeepAlive) -> Self {
        Self::PregameKeepAlive(m)
    }
}

impl From<EncryptedEnvelope> for AnyMessage {
    fn from(m: EncryptedEnvelope) -> Self {
        Self::EncryptedEnvelope(m)
    }
}

impl From<CombatLog> for AnyMessage {
    fn from(m: CombatLog) -> Self {
        Self::CombatLog(m)
    }
}

impl From<CostumeSaveRequest> for AnyMessage {
    fn from(m: CostumeSaveRequest) -> Self {
        Self::CostumeSaveRequest(m)
    }
}

impl From<SetActiveCostumeIndex> for AnyMessage {
    fn from(m: SetActiveCostumeIndex) -> Self {
        Self::SetActiveCostumeIndex(m)
    }
}

impl From<CostumeSaveResult> for AnyMessage {
    fn from(m: CostumeSaveResult) -> Self {
        Self::CostumeSaveResult(m)
    }
}

impl From<CostumeItemUnlockSingleResult> for AnyMessage {
    fn from(m: CostumeItemUnlockSingleResult) -> Self {
        Self::CostumeItemUnlockSingleResult(m)
    }
}

impl From<CostumeUnlockedItemsSnapshot> for AnyMessage {
    fn from(m: CostumeUnlockedItemsSnapshot) -> Self {
        Self::CostumeUnlockedItemsSnapshot(m)
    }
}

impl From<CharacterCreate> for AnyMessage {
    fn from(m: CharacterCreate) -> Self {
        Self::CharacterCreate(m)
    }
}

impl From<PlainEnvelope> for AnyMessage {
    fn from(m: PlainEnvelope) -> Self {
        Self::PlainEnvelope(m)
    }
}

impl From<CharacterInitialize> for AnyMessage {
    fn from(m: CharacterInitialize) -> Self {
        Self::CharacterInitialize(m)
    }
}

impl From<RegisterWorldUnit> for AnyMessage {
    fn from(m: RegisterWorldUnit) -> Self {
        Self::RegisterWorldUnit(m)
    }
}

impl From<AccountStatus> for AnyMessage {
    fn from(m: AccountStatus) -> Self {
        Self::AccountStatus(m)
    }
}

impl From<CharacterDelete> for AnyMessage {
    fn from(m: CharacterDelete) -> Self {
        Self::CharacterDelete(m)
    }
}

impl From<UnitDestroy> for AnyMessage {
    fn from(m: UnitDestroy) -> Self {
        Self::UnitDestroy(m)
    }
}

impl From<DialogOpened> for AnyMessage {
    fn from(m: DialogOpened) -> Self {
        Self::DialogOpened(m)
    }
}

impl From<DialogStart> for AnyMessage {
    fn from(m: DialogStart) -> Self {
        Self::DialogStart(m)
    }
}

impl From<DialogEnd> for AnyMessage {
    fn from(m: DialogEnd) -> Self {
        Self::DialogEnd(m)
    }
}

impl From<ServerLuaEvent> for AnyMessage {
    fn from(m: ServerLuaEvent) -> Self {
        Self::ServerLuaEvent(m)
    }
}

impl From<QuestAbandon> for AnyMessage {
    fn from(m: QuestAbandon) -> Self {
        Self::QuestAbandon(m)
    }
}

impl From<QuestAccept> for AnyMessage {
    fn from(m: QuestAccept) -> Self {
        Self::QuestAccept(m)
    }
}

impl From<QuestState> for AnyMessage {
    fn from(m: QuestState) -> Self {
        Self::QuestState(m)
    }
}

impl From<QuestComplete> for AnyMessage {
    fn from(m: QuestComplete) -> Self {
        Self::QuestComplete(m)
    }
}

impl From<QuestIgnore> for AnyMessage {
    fn from(m: QuestIgnore) -> Self {
        Self::QuestIgnore(m)
    }
}

impl From<QuestInit> for AnyMessage {
    fn from(m: QuestInit) -> Self {
        Self::QuestInit(m)
    }
}

impl From<QuestMentioned> for AnyMessage {
    fn from(m: QuestMentioned) -> Self {
        Self::QuestMentioned(m)
    }
}

impl From<QuestObjectiveProgress> for AnyMessage {
    fn from(m: QuestObjectiveProgress) -> Self {
        Self::QuestObjectiveProgress(m)
    }
}

impl From<QuestPeriodicReset> for AnyMessage {
    fn from(m: QuestPeriodicReset) -> Self {
        Self::QuestPeriodicReset(m)
    }
}

impl From<QuestShareOffer> for AnyMessage {
    fn from(m: QuestShareOffer) -> Self {
        Self::QuestShareOffer(m)
    }
}

impl From<QuestTrack> for AnyMessage {
    fn from(m: QuestTrack) -> Self {
        Self::QuestTrack(m)
    }
}

impl From<QuestRetry> for AnyMessage {
    fn from(m: QuestRetry) -> Self {
        Self::QuestRetry(m)
    }
}

impl From<EnterWorldHandoff> for AnyMessage {
    fn from(m: EnterWorldHandoff) -> Self {
        Self::EnterWorldHandoff(m)
    }
}

impl From<Emote> for AnyMessage {
    fn from(m: Emote) -> Self {
        Self::Emote(m)
    }
}

impl From<UnitEmote> for AnyMessage {
    fn from(m: UnitEmote) -> Self {
        Self::UnitEmote(m)
    }
}

impl From<CostumeForgetUnlockedItem> for AnyMessage {
    fn from(m: CostumeForgetUnlockedItem) -> Self {
        Self::CostumeForgetUnlockedItem(m)
    }
}

impl From<WorldEnvelope> for AnyMessage {
    fn from(m: WorldEnvelope) -> Self {
        Self::WorldEnvelope(m)
    }
}

impl From<FriendshipAddByIdentity> for AnyMessage {
    fn from(m: FriendshipAddByIdentity) -> Self {
        Self::FriendshipAddByIdentity(m)
    }
}

impl From<FriendshipAddByName> for AnyMessage {
    fn from(m: FriendshipAddByName) -> Self {
        Self::FriendshipAddByName(m)
    }
}

impl From<FriendshipAdded> for AnyMessage {
    fn from(m: FriendshipAdded) -> Self {
        Self::FriendshipAdded(m)
    }
}

impl From<FriendshipInvitesSnapshot> for AnyMessage {
    fn from(m: FriendshipInvitesSnapshot) -> Self {
        Self::FriendshipInvitesSnapshot(m)
    }
}

impl From<FriendshipInviteRemoved> for AnyMessage {
    fn from(m: FriendshipInviteRemoved) -> Self {
        Self::FriendshipInviteRemoved(m)
    }
}

impl From<FriendshipInviteRespond> for AnyMessage {
    fn from(m: FriendshipInviteRespond) -> Self {
        Self::FriendshipInviteRespond(m)
    }
}

impl From<FriendshipInvitesMarkSeen> for AnyMessage {
    fn from(m: FriendshipInvitesMarkSeen) -> Self {
        Self::FriendshipInvitesMarkSeen(m)
    }
}

impl From<FriendshipSnapshot> for AnyMessage {
    fn from(m: FriendshipSnapshot) -> Self {
        Self::FriendshipSnapshot(m)
    }
}

impl From<FriendshipRemoveByIdentity> for AnyMessage {
    fn from(m: FriendshipRemoveByIdentity) -> Self {
        Self::FriendshipRemoveByIdentity(m)
    }
}

impl From<FriendshipRemoveByName> for AnyMessage {
    fn from(m: FriendshipRemoveByName) -> Self {
        Self::FriendshipRemoveByName(m)
    }
}

impl From<FriendshipRemoved> for AnyMessage {
    fn from(m: FriendshipRemoved) -> Self {
        Self::FriendshipRemoved(m)
    }
}

impl From<FriendshipResult> for AnyMessage {
    fn from(m: FriendshipResult) -> Self {
        Self::FriendshipResult(m)
    }
}

impl From<FriendshipOnlineStatusUpdate> for AnyMessage {
    fn from(m: FriendshipOnlineStatusUpdate) -> Self {
        Self::FriendshipOnlineStatusUpdate(m)
    }
}

impl From<FortunesFlipCardRequest> for AnyMessage {
    fn from(m: FortunesFlipCardRequest) -> Self {
        Self::FortunesFlipCardRequest(m)
    }
}

impl From<FortunesCardFlipUpdate> for AnyMessage {
    fn from(m: FortunesCardFlipUpdate) -> Self {
        Self::FortunesCardFlipUpdate(m)
    }
}

impl From<FortunesErrorOrStatus> for AnyMessage {
    fn from(m: FortunesErrorOrStatus) -> Self {
        Self::FortunesErrorOrStatus(m)
    }
}

impl From<FortunesSessionAndDrawResult> for AnyMessage {
    fn from(m: FortunesSessionAndDrawResult) -> Self {
        Self::FortunesSessionAndDrawResult(m)
    }
}

impl From<FortunesLootPoolSnapshot> for AnyMessage {
    fn from(m: FortunesLootPoolSnapshot) -> Self {
        Self::FortunesLootPoolSnapshot(m)
    }
}

impl From<FortunesOpenSessionRequest> for AnyMessage {
    fn from(m: FortunesOpenSessionRequest) -> Self {
        Self::FortunesOpenSessionRequest(m)
    }
}

impl From<FortunesSpendCoinRequest> for AnyMessage {
    fn from(m: FortunesSpendCoinRequest) -> Self {
        Self::FortunesSpendCoinRequest(m)
    }
}

impl From<RealmRedirect> for AnyMessage {
    fn from(m: RealmRedirect) -> Self {
        Self::RealmRedirect(m)
    }
}

impl From<InboundWorldEnvelope> for AnyMessage {
    fn from(m: InboundWorldEnvelope) -> Self {
        Self::InboundWorldEnvelope(m)
    }
}

impl From<RealmBroadcast> for AnyMessage {
    fn from(m: RealmBroadcast) -> Self {
        Self::RealmBroadcast(m)
    }
}

impl From<LoginBlob> for AnyMessage {
    fn from(m: LoginBlob) -> Self {
        Self::LoginBlob(m)
    }
}

impl From<GroupMemberAdded> for AnyMessage {
    fn from(m: GroupMemberAdded) -> Self {
        Self::GroupMemberAdded(m)
    }
}

impl From<GroupSetFlags> for AnyMessage {
    fn from(m: GroupSetFlags) -> Self {
        Self::GroupSetFlags(m)
    }
}

impl From<GroupSetMemberFlags> for AnyMessage {
    fn from(m: GroupSetMemberFlags) -> Self {
        Self::GroupSetMemberFlags(m)
    }
}

impl From<GroupFlagsChanged> for AnyMessage {
    fn from(m: GroupFlagsChanged) -> Self {
        Self::GroupFlagsChanged(m)
    }
}

impl From<GroupSetInstanceDifficulty> for AnyMessage {
    fn from(m: GroupSetInstanceDifficulty) -> Self {
        Self::GroupSetInstanceDifficulty(m)
    }
}

impl From<GroupInvite> for AnyMessage {
    fn from(m: GroupInvite) -> Self {
        Self::GroupInvite(m)
    }
}

impl From<GroupInviteResponse> for AnyMessage {
    fn from(m: GroupInviteResponse) -> Self {
        Self::GroupInviteResponse(m)
    }
}

impl From<GroupInviteResult> for AnyMessage {
    fn from(m: GroupInviteResult) -> Self {
        Self::GroupInviteResult(m)
    }
}

impl From<GroupInvited> for AnyMessage {
    fn from(m: GroupInvited) -> Self {
        Self::GroupInvited(m)
    }
}

impl From<GroupJoined> for AnyMessage {
    fn from(m: GroupJoined) -> Self {
        Self::GroupJoined(m)
    }
}

impl From<GroupKick> for AnyMessage {
    fn from(m: GroupKick) -> Self {
        Self::GroupKick(m)
    }
}

impl From<GroupLeave> for AnyMessage {
    fn from(m: GroupLeave) -> Self {
        Self::GroupLeave(m)
    }
}

impl From<GroupLeft> for AnyMessage {
    fn from(m: GroupLeft) -> Self {
        Self::GroupLeft(m)
    }
}

impl From<GroupSetLootRules> for AnyMessage {
    fn from(m: GroupSetLootRules) -> Self {
        Self::GroupSetLootRules(m)
    }
}

impl From<GroupLootRulesChanged> for AnyMessage {
    fn from(m: GroupLootRulesChanged) -> Self {
        Self::GroupLootRulesChanged(m)
    }
}

impl From<GroupSetTargetMarker> for AnyMessage {
    fn from(m: GroupSetTargetMarker) -> Self {
        Self::GroupSetTargetMarker(m)
    }
}

impl From<GroupMemberFlagsChanged> for AnyMessage {
    fn from(m: GroupMemberFlagsChanged) -> Self {
        Self::GroupMemberFlagsChanged(m)
    }
}

impl From<GroupActionResult> for AnyMessage {
    fn from(m: GroupActionResult) -> Self {
        Self::GroupActionResult(m)
    }
}

impl From<GroupPromote> for AnyMessage {
    fn from(m: GroupPromote) -> Self {
        Self::GroupPromote(m)
    }
}

impl From<GroupLeaderChanged> for AnyMessage {
    fn from(m: GroupLeaderChanged) -> Self {
        Self::GroupLeaderChanged(m)
    }
}

impl From<GroupReadyCheckStart> for AnyMessage {
    fn from(m: GroupReadyCheckStart) -> Self {
        Self::GroupReadyCheckStart(m)
    }
}

impl From<GroupReadyCheckStarted> for AnyMessage {
    fn from(m: GroupReadyCheckStarted) -> Self {
        Self::GroupReadyCheckStarted(m)
    }
}

impl From<GroupMemberRemoved> for AnyMessage {
    fn from(m: GroupMemberRemoved) -> Self {
        Self::GroupMemberRemoved(m)
    }
}

impl From<GroupTargetMarkerSet> for AnyMessage {
    fn from(m: GroupTargetMarkerSet) -> Self {
        Self::GroupTargetMarkerSet(m)
    }
}

impl From<QuestShareResponse> for AnyMessage {
    fn from(m: QuestShareResponse) -> Self {
        Self::QuestShareResponse(m)
    }
}

impl From<QuestShare> for AnyMessage {
    fn from(m: QuestShare) -> Self {
        Self::QuestShare(m)
    }
}

impl From<QuestShareResult> for AnyMessage {
    fn from(m: QuestShareResult) -> Self {
        Self::QuestShareResult(m)
    }
}

impl From<GroupMemberStats> for AnyMessage {
    fn from(m: GroupMemberStats) -> Self {
        Self::GroupMemberStats(m)
    }
}

impl From<GroupMemberPlace> for AnyMessage {
    fn from(m: GroupMemberPlace) -> Self {
        Self::GroupMemberPlace(m)
    }
}

impl From<GroupMemberPositions> for AnyMessage {
    fn from(m: GroupMemberPositions) -> Self {
        Self::GroupMemberPositions(m)
    }
}

impl From<AbilityButton> for AnyMessage {
    fn from(m: AbilityButton) -> Self {
        Self::AbilityButton(m)
    }
}

impl From<HousingPlacedResidences> for AnyMessage {
    fn from(m: HousingPlacedResidences) -> Self {
        Self::HousingPlacedResidences(m)
    }
}

impl From<HousingDecorRecords> for AnyMessage {
    fn from(m: HousingDecorRecords) -> Self {
        Self::HousingDecorRecords(m)
    }
}

impl From<HousingResidenceRecords> for AnyMessage {
    fn from(m: HousingResidenceRecords) -> Self {
        Self::HousingResidenceRecords(m)
    }
}

impl From<HousingPlotRecords> for AnyMessage {
    fn from(m: HousingPlotRecords) -> Self {
        Self::HousingPlotRecords(m)
    }
}

impl From<HousingDecorPropTransform> for AnyMessage {
    fn from(m: HousingDecorPropTransform) -> Self {
        Self::HousingDecorPropTransform(m)
    }
}

impl From<DepositDecorItem> for AnyMessage {
    fn from(m: DepositDecorItem) -> Self {
        Self::DepositDecorItem(m)
    }
}

impl From<RequestCommunityRemoveResidence> for AnyMessage {
    fn from(m: RequestCommunityRemoveResidence) -> Self {
        Self::RequestCommunityRemoveResidence(m)
    }
}

impl From<CrateAllDecor> for AnyMessage {
    fn from(m: CrateAllDecor) -> Self {
        Self::CrateAllDecor(m)
    }
}

impl From<HousingUnsent04ED> for AnyMessage {
    fn from(m: HousingUnsent04ED) -> Self {
        Self::HousingUnsent04ED(m)
    }
}

impl From<DonateDecorToCommunity> for AnyMessage {
    fn from(m: DonateDecorToCommunity) -> Self {
        Self::DonateDecorToCommunity(m)
    }
}

impl From<HousingHarvestItemsSent> for AnyMessage {
    fn from(m: HousingHarvestItemsSent) -> Self {
        Self::HousingHarvestItemsSent(m)
    }
}

impl From<HousingNeighborhoodName> for AnyMessage {
    fn from(m: HousingNeighborhoodName) -> Self {
        Self::HousingNeighborhoodName(m)
    }
}

impl From<HousingUnsent0504> for AnyMessage {
    fn from(m: HousingUnsent0504) -> Self {
        Self::HousingUnsent0504(m)
    }
}

impl From<HousingNeighborhoodRecords> for AnyMessage {
    fn from(m: HousingNeighborhoodRecords) -> Self {
        Self::HousingNeighborhoodRecords(m)
    }
}

impl From<HousingNeighborRecords> for AnyMessage {
    fn from(m: HousingNeighborRecords) -> Self {
        Self::HousingNeighborRecords(m)
    }
}

impl From<HousingPlugCatalog> for AnyMessage {
    fn from(m: HousingPlugCatalog) -> Self {
        Self::HousingPlugCatalog(m)
    }
}

impl From<ModifyResidenceDecor> for AnyMessage {
    fn from(m: ModifyResidenceDecor) -> Self {
        Self::ModifyResidenceDecor(m)
    }
}

impl From<UpdateHousingDecor> for AnyMessage {
    fn from(m: UpdateHousingDecor) -> Self {
        Self::UpdateHousingDecor(m)
    }
}

impl From<UpdateInteriorWallpaper> for AnyMessage {
    fn from(m: UpdateInteriorWallpaper) -> Self {
        Self::UpdateInteriorWallpaper(m)
    }
}

impl From<SetResidenceOptions> for AnyMessage {
    fn from(m: SetResidenceOptions) -> Self {
        Self::SetResidenceOptions(m)
    }
}

impl From<UpdateHousingPlug> for AnyMessage {
    fn from(m: UpdateHousingPlug) -> Self {
        Self::UpdateHousingPlug(m)
    }
}

impl From<InviteHousingNeighbor> for AnyMessage {
    fn from(m: InviteHousingNeighbor) -> Self {
        Self::InviteHousingNeighbor(m)
    }
}

impl From<AnswerNeighborInvite> for AnyMessage {
    fn from(m: AnswerNeighborInvite) -> Self {
        Self::AnswerNeighborInvite(m)
    }
}

impl From<HousingNeighborInvite> for AnyMessage {
    fn from(m: HousingNeighborInvite) -> Self {
        Self::HousingNeighborInvite(m)
    }
}

impl From<EvictHousingNeighbor> for AnyMessage {
    fn from(m: EvictHousingNeighbor) -> Self {
        Self::EvictHousingNeighbor(m)
    }
}

impl From<HousingNeighborEntry0516> for AnyMessage {
    fn from(m: HousingNeighborEntry0516) -> Self {
        Self::HousingNeighborEntry0516(m)
    }
}

impl From<SetNeighborPermission> for AnyMessage {
    fn from(m: SetNeighborPermission) -> Self {
        Self::SetNeighborPermission(m)
    }
}

impl From<HousingNeighborUpdate> for AnyMessage {
    fn from(m: HousingNeighborUpdate) -> Self {
        Self::HousingNeighborUpdate(m)
    }
}

impl From<HousingPlotDecorCrated> for AnyMessage {
    fn from(m: HousingPlotDecorCrated) -> Self {
        Self::HousingPlotDecorCrated(m)
    }
}

impl From<HousingUnsent0522> for AnyMessage {
    fn from(m: HousingUnsent0522) -> Self {
        Self::HousingUnsent0522(m)
    }
}

impl From<HousingUnsent0523> for AnyMessage {
    fn from(m: HousingUnsent0523) -> Self {
        Self::HousingUnsent0523(m)
    }
}

impl From<RequestPlugCatalog> for AnyMessage {
    fn from(m: RequestPlugCatalog) -> Self {
        Self::RequestPlugCatalog(m)
    }
}

impl From<HousingCommunitySearchRecords> for AnyMessage {
    fn from(m: HousingCommunitySearchRecords) -> Self {
        Self::HousingCommunitySearchRecords(m)
    }
}

impl From<HousingResidenceSearchRecords> for AnyMessage {
    fn from(m: HousingResidenceSearchRecords) -> Self {
        Self::HousingResidenceSearchRecords(m)
    }
}

impl From<RenameResidence> for AnyMessage {
    fn from(m: RenameResidence) -> Self {
        Self::RenameResidence(m)
    }
}

impl From<RequestHousingPlacedResidences> for AnyMessage {
    fn from(m: RequestHousingPlacedResidences) -> Self {
        Self::RequestHousingPlacedResidences(m)
    }
}

impl From<RequestCommunityPlacement> for AnyMessage {
    fn from(m: RequestCommunityPlacement) -> Self {
        Self::RequestCommunityPlacement(m)
    }
}

impl From<RequestRandomCommunityList> for AnyMessage {
    fn from(m: RequestRandomCommunityList) -> Self {
        Self::RequestRandomCommunityList(m)
    }
}

impl From<RequestRandomResidenceList> for AnyMessage {
    fn from(m: RequestRandomResidenceList) -> Self {
        Self::RequestRandomResidenceList(m)
    }
}

impl From<RequestReturnHome> for AnyMessage {
    fn from(m: RequestReturnHome) -> Self {
        Self::RequestReturnHome(m)
    }
}

impl From<HousingUnnamed052F> for AnyMessage {
    fn from(m: HousingUnnamed052F) -> Self {
        Self::HousingUnnamed052F(m)
    }
}

impl From<VisitHousingResidence> for AnyMessage {
    fn from(m: VisitHousingResidence) -> Self {
        Self::VisitHousingResidence(m)
    }
}

impl From<HousingResidencePrivilege> for AnyMessage {
    fn from(m: HousingResidencePrivilege) -> Self {
        Self::HousingResidencePrivilege(m)
    }
}

impl From<HousingResult> for AnyMessage {
    fn from(m: HousingResult) -> Self {
        Self::HousingResult(m)
    }
}

impl From<SetCommunityPrivacy> for AnyMessage {
    fn from(m: SetCommunityPrivacy) -> Self {
        Self::SetCommunityPrivacy(m)
    }
}

impl From<BindHousingDecorUnit> for AnyMessage {
    fn from(m: BindHousingDecorUnit) -> Self {
        Self::BindHousingDecorUnit(m)
    }
}

impl From<HousingPlotPresentationUpdate> for AnyMessage {
    fn from(m: HousingPlotPresentationUpdate) -> Self {
        Self::HousingPlotPresentationUpdate(m)
    }
}

impl From<SetResidenceEditMode> for AnyMessage {
    fn from(m: SetResidenceEditMode) -> Self {
        Self::SetResidenceEditMode(m)
    }
}

impl From<InspectUnitRequest> for AnyMessage {
    fn from(m: InspectUnitRequest) -> Self {
        Self::InspectUnitRequest(m)
    }
}

impl From<InspectUnitResponse> for AnyMessage {
    fn from(m: InspectUnitResponse) -> Self {
        Self::InspectUnitResponse(m)
    }
}

impl From<ItemFlags> for AnyMessage {
    fn from(m: ItemFlags) -> Self {
        Self::ItemFlags(m)
    }
}

impl From<ItemSwap> for AnyMessage {
    fn from(m: ItemSwap) -> Self {
        Self::ItemSwap(m)
    }
}

impl From<ItemMove> for AnyMessage {
    fn from(m: ItemMove) -> Self {
        Self::ItemMove(m)
    }
}

impl From<ItemOperationError> for AnyMessage {
    fn from(m: ItemOperationError) -> Self {
        Self::ItemOperationError(m)
    }
}

impl From<ItemInstanceData> for AnyMessage {
    fn from(m: ItemInstanceData) -> Self {
        Self::ItemInstanceData(m)
    }
}

impl From<ItemMultipliers> for AnyMessage {
    fn from(m: ItemMultipliers) -> Self {
        Self::ItemMultipliers(m)
    }
}

impl From<ItemSlotValues> for AnyMessage {
    fn from(m: ItemSlotValues) -> Self {
        Self::ItemSlotValues(m)
    }
}

impl From<InputKeySetRequest> for AnyMessage {
    fn from(m: InputKeySetRequest) -> Self {
        Self::InputKeySetRequest(m)
    }
}

impl From<LeavePendingRemovalInstance> for AnyMessage {
    fn from(m: LeavePendingRemovalInstance) -> Self {
        Self::LeavePendingRemovalInstance(m)
    }
}

impl From<SessionAuth> for AnyMessage {
    fn from(m: SessionAuth) -> Self {
        Self::SessionAuth(m)
    }
}

impl From<LoginFlag> for AnyMessage {
    fn from(m: LoginFlag) -> Self {
        Self::LoginFlag(m)
    }
}

impl From<LoginRequest> for AnyMessage {
    fn from(m: LoginRequest) -> Self {
        Self::LoginRequest(m)
    }
}

impl From<LeaveWorld> for AnyMessage {
    fn from(m: LeaveWorld) -> Self {
        Self::LeaveWorld(m)
    }
}

impl From<CharacterInfoRequest> for AnyMessage {
    fn from(m: CharacterInfoRequest) -> Self {
        Self::CharacterInfoRequest(m)
    }
}

impl From<CharacterNameReply> for AnyMessage {
    fn from(m: CharacterNameReply) -> Self {
        Self::CharacterNameReply(m)
    }
}

impl From<CharacterInfoReply> for AnyMessage {
    fn from(m: CharacterInfoReply) -> Self {
        Self::CharacterInfoReply(m)
    }
}

impl From<MailActionResult> for AnyMessage {
    fn from(m: MailActionResult) -> Self {
        Self::MailActionResult(m)
    }
}

impl From<MailList> for AnyMessage {
    fn from(m: MailList) -> Self {
        Self::MailList(m)
    }
}

impl From<MailRemoved> for AnyMessage {
    fn from(m: MailRemoved) -> Self {
        Self::MailRemoved(m)
    }
}

impl From<MailAttachmentTaken> for AnyMessage {
    fn from(m: MailAttachmentTaken) -> Self {
        Self::MailAttachmentTaken(m)
    }
}

impl From<MatchingRoleCheckResponse> for AnyMessage {
    fn from(m: MatchingRoleCheckResponse) -> Self {
        Self::MatchingRoleCheckResponse(m)
    }
}

impl From<LeaveAllQueues> for AnyMessage {
    fn from(m: LeaveAllQueues) -> Self {
        Self::LeaveAllQueues(m)
    }
}

impl From<LeaveQueue> for AnyMessage {
    fn from(m: LeaveQueue) -> Self {
        Self::LeaveQueue(m)
    }
}

impl From<LeaveQueueAsGroup> for AnyMessage {
    fn from(m: LeaveQueueAsGroup) -> Self {
        Self::LeaveQueueAsGroup(m)
    }
}

impl From<MatchReadyCancel> for AnyMessage {
    fn from(m: MatchReadyCancel) -> Self {
        Self::MatchReadyCancel(m)
    }
}

impl From<MatchFinished> for AnyMessage {
    fn from(m: MatchFinished) -> Self {
        Self::MatchFinished(m)
    }
}

impl From<MatchEntered> for AnyMessage {
    fn from(m: MatchEntered) -> Self {
        Self::MatchEntered(m)
    }
}

impl From<MatchExited> for AnyMessage {
    fn from(m: MatchExited) -> Self {
        Self::MatchExited(m)
    }
}

impl From<MatchReadyInProgress> for AnyMessage {
    fn from(m: MatchReadyInProgress) -> Self {
        Self::MatchReadyInProgress(m)
    }
}

impl From<MatchJoined> for AnyMessage {
    fn from(m: MatchJoined) -> Self {
        Self::MatchJoined(m)
    }
}

impl From<MatchReadyResponse> for AnyMessage {
    fn from(m: MatchReadyResponse) -> Self {
        Self::MatchReadyResponse(m)
    }
}

impl From<MatchReady> for AnyMessage {
    fn from(m: MatchReady) -> Self {
        Self::MatchReady(m)
    }
}

impl From<PendingMemberUpdate> for AnyMessage {
    fn from(m: PendingMemberUpdate) -> Self {
        Self::PendingMemberUpdate(m)
    }
}

impl From<LookForMatchReplacements> for AnyMessage {
    fn from(m: LookForMatchReplacements) -> Self {
        Self::LookForMatchReplacements(m)
    }
}

impl From<LeaveGame> for AnyMessage {
    fn from(m: LeaveGame) -> Self {
        Self::LeaveGame(m)
    }
}

impl From<MatchLeft> for AnyMessage {
    fn from(m: MatchLeft) -> Self {
        Self::MatchLeft(m)
    }
}

impl From<QueueJoined> for AnyMessage {
    fn from(m: QueueJoined) -> Self {
        Self::QueueJoined(m)
    }
}

impl From<QueueResult> for AnyMessage {
    fn from(m: QueueResult) -> Self {
        Self::QueueResult(m)
    }
}

impl From<QueueState> for AnyMessage {
    fn from(m: QueueState) -> Self {
        Self::QueueState(m)
    }
}

impl From<QueueForMatch> for AnyMessage {
    fn from(m: QueueForMatch) -> Self {
        Self::QueueForMatch(m)
    }
}

impl From<RoleCheckStarted> for AnyMessage {
    fn from(m: RoleCheckStarted) -> Self {
        Self::RoleCheckStarted(m)
    }
}

impl From<MatchLookingForReplacements> for AnyMessage {
    fn from(m: MatchLookingForReplacements) -> Self {
        Self::MatchLookingForReplacements(m)
    }
}

impl From<QueuePartyForMatch> for AnyMessage {
    fn from(m: QueuePartyForMatch) -> Self {
        Self::QueuePartyForMatch(m)
    }
}

impl From<QueueRandomMatch> for AnyMessage {
    fn from(m: QueueRandomMatch) -> Self {
        Self::QueueRandomMatch(m)
    }
}

impl From<QueueRandomPartyMatch> for AnyMessage {
    fn from(m: QueueRandomPartyMatch) -> Self {
        Self::QueueRandomPartyMatch(m)
    }
}

impl From<StopLookingForMatchReplacements> for AnyMessage {
    fn from(m: StopLookingForMatchReplacements) -> Self {
        Self::StopLookingForMatchReplacements(m)
    }
}

impl From<MatchStoppedLookingForReplacements> for AnyMessage {
    fn from(m: MatchStoppedLookingForReplacements) -> Self {
        Self::MatchStoppedLookingForReplacements(m)
    }
}

impl From<TransferIntoMatch> for AnyMessage {
    fn from(m: TransferIntoMatch) -> Self {
        Self::TransferIntoMatch(m)
    }
}

impl From<MovementControlMode> for AnyMessage {
    fn from(m: MovementControlMode) -> Self {
        Self::MovementControlMode(m)
    }
}

impl From<ControlAck> for AnyMessage {
    fn from(m: ControlAck) -> Self {
        Self::ControlAck(m)
    }
}

impl From<SetControlledUnit> for AnyMessage {
    fn from(m: SetControlledUnit) -> Self {
        Self::SetControlledUnit(m)
    }
}

impl From<ClientUnitCommands> for AnyMessage {
    fn from(m: ClientUnitCommands) -> Self {
        Self::ClientUnitCommands(m)
    }
}

impl From<UnitCommands> for AnyMessage {
    fn from(m: UnitCommands) -> Self {
        Self::UnitCommands(m)
    }
}

impl From<ControlRevoked> for AnyMessage {
    fn from(m: ControlRevoked) -> Self {
        Self::ControlRevoked(m)
    }
}

impl From<ZoneChanged> for AnyMessage {
    fn from(m: ZoneChanged) -> Self {
        Self::ZoneChanged(m)
    }
}

impl From<ClientOptionValue> for AnyMessage {
    fn from(m: ClientOptionValue) -> Self {
        Self::ClientOptionValue(m)
    }
}

impl From<LoginFailure> for AnyMessage {
    fn from(m: LoginFailure) -> Self {
        Self::LoginFailure(m)
    }
}

impl From<DisabledGameplaySystems> for AnyMessage {
    fn from(m: DisabledGameplaySystems) -> Self {
        Self::DisabledGameplaySystems(m)
    }
}

impl From<PrerequisiteFailure> for AnyMessage {
    fn from(m: PrerequisiteFailure) -> Self {
        Self::PrerequisiteFailure(m)
    }
}

impl From<ExperimentationOpen> for AnyMessage {
    fn from(m: ExperimentationOpen) -> Self {
        Self::ExperimentationOpen(m)
    }
}

impl From<ScanBotState> for AnyMessage {
    fn from(m: ScanBotState) -> Self {
        Self::ScanBotState(m)
    }
}

impl From<ExperimentationSolved> for AnyMessage {
    fn from(m: ExperimentationSolved) -> Self {
        Self::ExperimentationSolved(m)
    }
}

impl From<SettlerBuildResult> for AnyMessage {
    fn from(m: SettlerBuildResult) -> Self {
        Self::SettlerBuildResult(m)
    }
}

impl From<SettlerDepotOpen> for AnyMessage {
    fn from(m: SettlerDepotOpen) -> Self {
        Self::SettlerDepotOpen(m)
    }
}

impl From<SettlerHubStatus> for AnyMessage {
    fn from(m: SettlerHubStatus) -> Self {
        Self::SettlerHubStatus(m)
    }
}

impl From<SettlerHubReward> for AnyMessage {
    fn from(m: SettlerHubReward) -> Self {
        Self::SettlerHubReward(m)
    }
}

impl From<SettlerBuildTier> for AnyMessage {
    fn from(m: SettlerBuildTier) -> Self {
        Self::SettlerBuildTier(m)
    }
}

impl From<SettlerGroupStatus> for AnyMessage {
    fn from(m: SettlerGroupStatus) -> Self {
        Self::SettlerGroupStatus(m)
    }
}

impl From<SettlerImprovementUsed> for AnyMessage {
    fn from(m: SettlerImprovementUsed) -> Self {
        Self::SettlerImprovementUsed(m)
    }
}

impl From<SettlerInfrastructureComplete> for AnyMessage {
    fn from(m: SettlerInfrastructureComplete) -> Self {
        Self::SettlerInfrastructureComplete(m)
    }
}

impl From<SettlerInfrastructureUpdate> for AnyMessage {
    fn from(m: SettlerInfrastructureUpdate) -> Self {
        Self::SettlerInfrastructureUpdate(m)
    }
}

impl From<SettlerInfrastructureStarted> for AnyMessage {
    fn from(m: SettlerInfrastructureStarted) -> Self {
        Self::SettlerInfrastructureStarted(m)
    }
}

impl From<SoldierBuildOpen> for AnyMessage {
    fn from(m: SoldierBuildOpen) -> Self {
        Self::SoldierBuildOpen(m)
    }
}

impl From<SoldierOrdersText> for AnyMessage {
    fn from(m: SoldierOrdersText) -> Self {
        Self::SoldierOrdersText(m)
    }
}

impl From<SoldierHoldoutUnitAdd> for AnyMessage {
    fn from(m: SoldierHoldoutUnitAdd) -> Self {
        Self::SoldierHoldoutUnitAdd(m)
    }
}

impl From<SoldierHoldoutNextWave> for AnyMessage {
    fn from(m: SoldierHoldoutNextWave) -> Self {
        Self::SoldierHoldoutNextWave(m)
    }
}

impl From<SoldierHoldoutUnitRemove> for AnyMessage {
    fn from(m: SoldierHoldoutUnitRemove) -> Self {
        Self::SoldierHoldoutUnitRemove(m)
    }
}

impl From<SoldierHoldoutStatus> for AnyMessage {
    fn from(m: SoldierHoldoutStatus) -> Self {
        Self::SoldierHoldoutStatus(m)
    }
}

impl From<SoldierHoldoutEnd> for AnyMessage {
    fn from(m: SoldierHoldoutEnd) -> Self {
        Self::SoldierHoldoutEnd(m)
    }
}

impl From<SoldierBuildRequest> for AnyMessage {
    fn from(m: SoldierBuildRequest) -> Self {
        Self::SoldierBuildRequest(m)
    }
}

impl From<SoldierWhackAMoleBurrows> for AnyMessage {
    fn from(m: SoldierWhackAMoleBurrows) -> Self {
        Self::SoldierWhackAMoleBurrows(m)
    }
}

impl From<SoldierHoldoutDeath> for AnyMessage {
    fn from(m: SoldierHoldoutDeath) -> Self {
        Self::SoldierHoldoutDeath(m)
    }
}

impl From<SoldierBuildCredits> for AnyMessage {
    fn from(m: SoldierBuildCredits) -> Self {
        Self::SoldierBuildCredits(m)
    }
}

impl From<SoldierTowerBuilt> for AnyMessage {
    fn from(m: SoldierTowerBuilt) -> Self {
        Self::SoldierTowerBuilt(m)
    }
}

impl From<CancelPendingWorldRemoval0687> for AnyMessage {
    fn from(m: CancelPendingWorldRemoval0687) -> Self {
        Self::CancelPendingWorldRemoval0687(m)
    }
}

impl From<CancelPendingWorldRemoval0688> for AnyMessage {
    fn from(m: CancelPendingWorldRemoval0688) -> Self {
        Self::CancelPendingWorldRemoval0688(m)
    }
}

impl From<PendingWorldRemovalWarning> for AnyMessage {
    fn from(m: PendingWorldRemovalWarning) -> Self {
        Self::PendingWorldRemovalWarning(m)
    }
}

impl From<ActionBarUnitPetCommand> for AnyMessage {
    fn from(m: ActionBarUnitPetCommand) -> Self {
        Self::ActionBarUnitPetCommand(m)
    }
}

impl From<ScanBotName> for AnyMessage {
    fn from(m: ScanBotName) -> Self {
        Self::ScanBotName(m)
    }
}

impl From<PetFlairUnlocked> for AnyMessage {
    fn from(m: PetFlairUnlocked) -> Self {
        Self::PetFlairUnlocked(m)
    }
}

impl From<PetSetStance> for AnyMessage {
    fn from(m: PetSetStance) -> Self {
        Self::PetSetStance(m)
    }
}

impl From<PetStanceChanged> for AnyMessage {
    fn from(m: PetStanceChanged) -> Self {
        Self::PetStanceChanged(m)
    }
}

impl From<PlayedTimeRequest> for AnyMessage {
    fn from(m: PlayedTimeRequest) -> Self {
        Self::PlayedTimeRequest(m)
    }
}

impl From<PlayedTimeResponse> for AnyMessage {
    fn from(m: PlayedTimeResponse) -> Self {
        Self::PlayedTimeResponse(m)
    }
}

impl From<PathChangeRequest> for AnyMessage {
    fn from(m: PathChangeRequest) -> Self {
        Self::PathChangeRequest(m)
    }
}

impl From<PathChangeResult> for AnyMessage {
    fn from(m: PathChangeResult) -> Self {
        Self::PathChangeResult(m)
    }
}

impl From<PathRefresh> for AnyMessage {
    fn from(m: PathRefresh) -> Self {
        Self::PathRefresh(m)
    }
}

impl From<PathEpisodeSnapshot> for AnyMessage {
    fn from(m: PathEpisodeSnapshot) -> Self {
        Self::PathEpisodeSnapshot(m)
    }
}

impl From<ScavengerClueUnitRemove> for AnyMessage {
    fn from(m: ScavengerClueUnitRemove) -> Self {
        Self::ScavengerClueUnitRemove(m)
    }
}

impl From<ScavengerClueRemove> for AnyMessage {
    fn from(m: ScavengerClueRemove) -> Self {
        Self::ScavengerClueRemove(m)
    }
}

impl From<ScavengerClueLocation> for AnyMessage {
    fn from(m: ScavengerClueLocation) -> Self {
        Self::ScavengerClueLocation(m)
    }
}

impl From<ScavengerClueUnits> for AnyMessage {
    fn from(m: ScavengerClueUnits) -> Self {
        Self::ScavengerClueUnits(m)
    }
}

impl From<PathMissionsUnlocked> for AnyMessage {
    fn from(m: PathMissionsUnlocked) -> Self {
        Self::PathMissionsUnlocked(m)
    }
}

impl From<PathMissionUpdate> for AnyMessage {
    fn from(m: PathMissionUpdate) -> Self {
        Self::PathMissionUpdate(m)
    }
}

impl From<PathInitialization> for AnyMessage {
    fn from(m: PathInitialization) -> Self {
        Self::PathInitialization(m)
    }
}

impl From<PathUnlockRequest> for AnyMessage {
    fn from(m: PathUnlockRequest) -> Self {
        Self::PathUnlockRequest(m)
    }
}

impl From<PathUnlockResult> for AnyMessage {
    fn from(m: PathUnlockResult) -> Self {
        Self::PathUnlockResult(m)
    }
}

impl From<PathSetCurrentEpisode> for AnyMessage {
    fn from(m: PathSetCurrentEpisode) -> Self {
        Self::PathSetCurrentEpisode(m)
    }
}

impl From<PTRCharacterCopy> for AnyMessage {
    fn from(m: PTRCharacterCopy) -> Self {
        Self::PTRCharacterCopy(m)
    }
}

impl From<PTRCharacterCopyQueued> for AnyMessage {
    fn from(m: PTRCharacterCopyQueued) -> Self {
        Self::PTRCharacterCopyQueued(m)
    }
}

impl From<PublicEventCastVote> for AnyMessage {
    fn from(m: PublicEventCastVote) -> Self {
        Self::PublicEventCastVote(m)
    }
}

impl From<PublicEventVoteStart> for AnyMessage {
    fn from(m: PublicEventVoteStart) -> Self {
        Self::PublicEventVoteStart(m)
    }
}

impl From<PublicEventVoteEnd> for AnyMessage {
    fn from(m: PublicEventVoteEnd) -> Self {
        Self::PublicEventVoteEnd(m)
    }
}

impl From<PublicEventVoteSync> for AnyMessage {
    fn from(m: PublicEventVoteSync) -> Self {
        Self::PublicEventVoteSync(m)
    }
}

impl From<PublicEventVoteTallied> for AnyMessage {
    fn from(m: PublicEventVoteTallied) -> Self {
        Self::PublicEventVoteTallied(m)
    }
}

impl From<QueueFinished> for AnyMessage {
    fn from(m: QueueFinished) -> Self {
        Self::QueueFinished(m)
    }
}

impl From<QueueStatus> for AnyMessage {
    fn from(m: QueueStatus) -> Self {
        Self::QueueStatus(m)
    }
}

impl From<RandomRollRequest> for AnyMessage {
    fn from(m: RandomRollRequest) -> Self {
        Self::RandomRollRequest(m)
    }
}

impl From<RandomRollResult> for AnyMessage {
    fn from(m: RandomRollResult) -> Self {
        Self::RandomRollResult(m)
    }
}

impl From<CinematicCameraVectorReport> for AnyMessage {
    fn from(m: CinematicCameraVectorReport) -> Self {
        Self::CinematicCameraVectorReport(m)
    }
}

impl From<CinematicCameraSplineReport> for AnyMessage {
    fn from(m: CinematicCameraSplineReport) -> Self {
        Self::CinematicCameraSplineReport(m)
    }
}

impl From<CinematicCameraUnitReport> for AnyMessage {
    fn from(m: CinematicCameraUnitReport) -> Self {
        Self::CinematicCameraUnitReport(m)
    }
}

impl From<CinematicState> for AnyMessage {
    fn from(m: CinematicState) -> Self {
        Self::CinematicState(m)
    }
}

impl From<CinematicWhiteOutFinished> for AnyMessage {
    fn from(m: CinematicWhiteOutFinished) -> Self {
        Self::CinematicWhiteOutFinished(m)
    }
}

impl From<LocalizedFloater> for AnyMessage {
    fn from(m: LocalizedFloater) -> Self {
        Self::LocalizedFloater(m)
    }
}

impl From<CommunicatorText> for AnyMessage {
    fn from(m: CommunicatorText) -> Self {
        Self::CommunicatorText(m)
    }
}

impl From<UnitSay> for AnyMessage {
    fn from(m: UnitSay) -> Self {
        Self::UnitSay(m)
    }
}

impl From<UnitDialogBlocked> for AnyMessage {
    fn from(m: UnitDialogBlocked) -> Self {
        Self::UnitDialogBlocked(m)
    }
}

impl From<CommunicatorMessage> for AnyMessage {
    fn from(m: CommunicatorMessage) -> Self {
        Self::CommunicatorMessage(m)
    }
}

impl From<StoryPanelById> for AnyMessage {
    fn from(m: StoryPanelById) -> Self {
        Self::StoryPanelById(m)
    }
}

impl From<StoryPanelText> for AnyMessage {
    fn from(m: StoryPanelText) -> Self {
        Self::StoryPanelText(m)
    }
}

impl From<UnitYell> for AnyMessage {
    fn from(m: UnitYell) -> Self {
        Self::UnitYell(m)
    }
}

impl From<RealmList> for AnyMessage {
    fn from(m: RealmList) -> Self {
        Self::RealmList(m)
    }
}

impl From<RealmTransferResult> for AnyMessage {
    fn from(m: RealmTransferResult) -> Self {
        Self::RealmTransferResult(m)
    }
}

impl From<PetDespawned> for AnyMessage {
    fn from(m: PetDespawned) -> Self {
        Self::PetDespawned(m)
    }
}

impl From<CharacterRename> for AnyMessage {
    fn from(m: CharacterRename) -> Self {
        Self::CharacterRename(m)
    }
}

impl From<SetCharacterTitle> for AnyMessage {
    fn from(m: SetCharacterTitle) -> Self {
        Self::SetCharacterTitle(m)
    }
}

impl From<ClaimDailyLoginRewards> for AnyMessage {
    fn from(m: ClaimDailyLoginRewards) -> Self {
        Self::ClaimDailyLoginRewards(m)
    }
}

impl From<OpenFortunesWorldNotify> for AnyMessage {
    fn from(m: OpenFortunesWorldNotify) -> Self {
        Self::OpenFortunesWorldNotify(m)
    }
}

impl From<ClaimPremiumLockboxKey> for AnyMessage {
    fn from(m: ClaimPremiumLockboxKey) -> Self {
        Self::ClaimPremiumLockboxKey(m)
    }
}

impl From<RealmJoinRedirect> for AnyMessage {
    fn from(m: RealmJoinRedirect) -> Self {
        Self::RealmJoinRedirect(m)
    }
}

impl From<RealmListRefreshRequest> for AnyMessage {
    fn from(m: RealmListRefreshRequest) -> Self {
        Self::RealmListRefreshRequest(m)
    }
}

impl From<ResetInstancesSlashRequest> for AnyMessage {
    fn from(m: ResetInstancesSlashRequest) -> Self {
        Self::ResetInstancesSlashRequest(m)
    }
}

impl From<RewardTrackEntryUpdate> for AnyMessage {
    fn from(m: RewardTrackEntryUpdate) -> Self {
        Self::RewardTrackEntryUpdate(m)
    }
}

impl From<ClaimRewardTrackPoint> for AnyMessage {
    fn from(m: ClaimRewardTrackPoint) -> Self {
        Self::ClaimRewardTrackPoint(m)
    }
}

impl From<ChooseActiveRewardTrack> for AnyMessage {
    fn from(m: ChooseActiveRewardTrack) -> Self {
        Self::ChooseActiveRewardTrack(m)
    }
}

impl From<RewardTracksSnapshot> for AnyMessage {
    fn from(m: RewardTracksSnapshot) -> Self {
        Self::RewardTracksSnapshot(m)
    }
}

impl From<RewardTrackProgressUpdate> for AnyMessage {
    fn from(m: RewardTrackProgressUpdate) -> Self {
        Self::RewardTrackProgressUpdate(m)
    }
}

impl From<CharacterSelect> for AnyMessage {
    fn from(m: CharacterSelect) -> Self {
        Self::CharacterSelect(m)
    }
}

impl From<SelectRealm> for AnyMessage {
    fn from(m: SelectRealm) -> Self {
        Self::SelectRealm(m)
    }
}

impl From<CharacterListRequest> for AnyMessage {
    fn from(m: CharacterListRequest) -> Self {
        Self::CharacterListRequest(m)
    }
}

impl From<SetInteraction> for AnyMessage {
    fn from(m: SetInteraction) -> Self {
        Self::SetInteraction(m)
    }
}

impl From<PetSetFlairInSlot> for AnyMessage {
    fn from(m: PetSetFlairInSlot) -> Self {
        Self::PetSetFlairInSlot(m)
    }
}

impl From<LootList> for AnyMessage {
    fn from(m: LootList) -> Self {
        Self::LootList(m)
    }
}

impl From<SpellGo> for AnyMessage {
    fn from(m: SpellGo) -> Self {
        Self::SpellGo(m)
    }
}

impl From<SpellEffectRemoved> for AnyMessage {
    fn from(m: SpellEffectRemoved) -> Self {
        Self::SpellEffectRemoved(m)
    }
}

impl From<SpellReflectedDamage> for AnyMessage {
    fn from(m: SpellReflectedDamage) -> Self {
        Self::SpellReflectedDamage(m)
    }
}

impl From<PlayerEffectRemoved> for AnyMessage {
    fn from(m: PlayerEffectRemoved) -> Self {
        Self::PlayerEffectRemoved(m)
    }
}

impl From<SpellEffectDamageList> for AnyMessage {
    fn from(m: SpellEffectDamageList) -> Self {
        Self::SpellEffectDamageList(m)
    }
}

impl From<SpellFinishWithReason> for AnyMessage {
    fn from(m: SpellFinishWithReason) -> Self {
        Self::SpellFinishWithReason(m)
    }
}

impl From<SpellFailed> for AnyMessage {
    fn from(m: SpellFailed) -> Self {
        Self::SpellFailed(m)
    }
}

impl From<SpellTargetResults> for AnyMessage {
    fn from(m: SpellTargetResults) -> Self {
        Self::SpellTargetResults(m)
    }
}

impl From<SpellCastResult> for AnyMessage {
    fn from(m: SpellCastResult) -> Self {
        Self::SpellCastResult(m)
    }
}

impl From<SpellStartOwn> for AnyMessage {
    fn from(m: SpellStartOwn) -> Self {
        Self::SpellStartOwn(m)
    }
}

impl From<SpellFinish> for AnyMessage {
    fn from(m: SpellFinish) -> Self {
        Self::SpellFinish(m)
    }
}

impl From<SpellStart> for AnyMessage {
    fn from(m: SpellStart) -> Self {
        Self::SpellStart(m)
    }
}

impl From<CancelCast> for AnyMessage {
    fn from(m: CancelCast) -> Self {
        Self::CancelCast(m)
    }
}

impl From<CancelBuff> for AnyMessage {
    fn from(m: CancelBuff) -> Self {
        Self::CancelBuff(m)
    }
}

impl From<SpellCooldown> for AnyMessage {
    fn from(m: SpellCooldown) -> Self {
        Self::SpellCooldown(m)
    }
}

impl From<SpellCooldownsCleared> for AnyMessage {
    fn from(m: SpellCooldownsCleared) -> Self {
        Self::SpellCooldownsCleared(m)
    }
}

impl From<SpellTargetDurationReset> for AnyMessage {
    fn from(m: SpellTargetDurationReset) -> Self {
        Self::SpellTargetDurationReset(m)
    }
}

impl From<SpellTargetStacks> for AnyMessage {
    fn from(m: SpellTargetStacks) -> Self {
        Self::SpellTargetStacks(m)
    }
}

impl From<SpellTargetsRemoved> for AnyMessage {
    fn from(m: SpellTargetsRemoved) -> Self {
        Self::SpellTargetsRemoved(m)
    }
}

impl From<SpellEffectDuration> for AnyMessage {
    fn from(m: SpellEffectDuration) -> Self {
        Self::SpellEffectDuration(m)
    }
}

impl From<SpellTargetStackRemoved> for AnyMessage {
    fn from(m: SpellTargetStackRemoved) -> Self {
        Self::SpellTargetStackRemoved(m)
    }
}

impl From<SpellThresholdClear> for AnyMessage {
    fn from(m: SpellThresholdClear) -> Self {
        Self::SpellThresholdClear(m)
    }
}

impl From<SpellThresholdCancel> for AnyMessage {
    fn from(m: SpellThresholdCancel) -> Self {
        Self::SpellThresholdCancel(m)
    }
}

impl From<SpellThresholdStart> for AnyMessage {
    fn from(m: SpellThresholdStart) -> Self {
        Self::SpellThresholdStart(m)
    }
}

impl From<SpellThresholdUpdate> for AnyMessage {
    fn from(m: SpellThresholdUpdate) -> Self {
        Self::SpellThresholdUpdate(m)
    }
}

impl From<SpellTargetAdded> for AnyMessage {
    fn from(m: SpellTargetAdded) -> Self {
        Self::SpellTargetAdded(m)
    }
}

impl From<SpellTargetEffectsExpired> for AnyMessage {
    fn from(m: SpellTargetEffectsExpired) -> Self {
        Self::SpellTargetEffectsExpired(m)
    }
}

impl From<StorefrontGiftOffer> for AnyMessage {
    fn from(m: StorefrontGiftOffer) -> Self {
        Self::StorefrontGiftOffer(m)
    }
}

impl From<StorefrontPurchaseOffer> for AnyMessage {
    fn from(m: StorefrontPurchaseOffer) -> Self {
        Self::StorefrontPurchaseOffer(m)
    }
}

impl From<StorefrontCatalogRequest> for AnyMessage {
    fn from(m: StorefrontCatalogRequest) -> Self {
        Self::StorefrontCatalogRequest(m)
    }
}

impl From<StorefrontHistoryRequest> for AnyMessage {
    fn from(m: StorefrontHistoryRequest) -> Self {
        Self::StorefrontHistoryRequest(m)
    }
}

impl From<ReportBug> for AnyMessage {
    fn from(m: ReportBug) -> Self {
        Self::ReportBug(m)
    }
}

impl From<SupportStuck> for AnyMessage {
    fn from(m: SupportStuck) -> Self {
        Self::SupportStuck(m)
    }
}

impl From<TakeAccountItem> for AnyMessage {
    fn from(m: TakeAccountItem) -> Self {
        Self::TakeAccountItem(m)
    }
}

impl From<TaxiLanding> for AnyMessage {
    fn from(m: TaxiLanding) -> Self {
        Self::TaxiLanding(m)
    }
}

impl From<ServerTimeOfDay> for AnyMessage {
    fn from(m: ServerTimeOfDay) -> Self {
        Self::ServerTimeOfDay(m)
    }
}

impl From<CraftingAdditive> for AnyMessage {
    fn from(m: CraftingAdditive) -> Self {
        Self::CraftingAdditive(m)
    }
}

impl From<ProfessionModifiers> for AnyMessage {
    fn from(m: ProfessionModifiers) -> Self {
        Self::ProfessionModifiers(m)
    }
}

impl From<CraftingAbandon> for AnyMessage {
    fn from(m: CraftingAbandon) -> Self {
        Self::CraftingAbandon(m)
    }
}

impl From<TradeskillPickTalent> for AnyMessage {
    fn from(m: TradeskillPickTalent) -> Self {
        Self::TradeskillPickTalent(m)
    }
}

impl From<CraftingCompleteCircuit> for AnyMessage {
    fn from(m: CraftingCompleteCircuit) -> Self {
        Self::CraftingCompleteCircuit(m)
    }
}

impl From<CraftingComplete> for AnyMessage {
    fn from(m: CraftingComplete) -> Self {
        Self::CraftingComplete(m)
    }
}

impl From<CraftingCraftItemCatalyst> for AnyMessage {
    fn from(m: CraftingCraftItemCatalyst) -> Self {
        Self::CraftingCraftItemCatalyst(m)
    }
}

impl From<CraftingCraftItem> for AnyMessage {
    fn from(m: CraftingCraftItem) -> Self {
        Self::CraftingCraftItem(m)
    }
}

impl From<CraftingFinish> for AnyMessage {
    fn from(m: CraftingFinish) -> Self {
        Self::CraftingFinish(m)
    }
}

impl From<CraftingCurrentCraft> for AnyMessage {
    fn from(m: CraftingCurrentCraft) -> Self {
        Self::CraftingCurrentCraft(m)
    }
}

impl From<ProfessionsLoad> for AnyMessage {
    fn from(m: ProfessionsLoad) -> Self {
        Self::ProfessionsLoad(m)
    }
}

impl From<TradeskillLearn> for AnyMessage {
    fn from(m: TradeskillLearn) -> Self {
        Self::TradeskillLearn(m)
    }
}

impl From<TradeskillResetTalents> for AnyMessage {
    fn from(m: TradeskillResetTalents) -> Self {
        Self::TradeskillResetTalents(m)
    }
}

impl From<RuneSlotAdd> for AnyMessage {
    fn from(m: RuneSlotAdd) -> Self {
        Self::RuneSlotAdd(m)
    }
}

impl From<RuneSlotClear> for AnyMessage {
    fn from(m: RuneSlotClear) -> Self {
        Self::RuneSlotClear(m)
    }
}

impl From<RuneInstall> for AnyMessage {
    fn from(m: RuneInstall) -> Self {
        Self::RuneInstall(m)
    }
}

impl From<RuneSlotReroll> for AnyMessage {
    fn from(m: RuneSlotReroll) -> Self {
        Self::RuneSlotReroll(m)
    }
}

impl From<TradeskillSigilResult> for AnyMessage {
    fn from(m: TradeskillSigilResult) -> Self {
        Self::TradeskillSigilResult(m)
    }
}

impl From<SchematicRemoveLearned> for AnyMessage {
    fn from(m: SchematicRemoveLearned) -> Self {
        Self::SchematicRemoveLearned(m)
    }
}

impl From<SchematicAddLearned> for AnyMessage {
    fn from(m: SchematicAddLearned) -> Self {
        Self::SchematicAddLearned(m)
    }
}

impl From<ProfessionUpdate> for AnyMessage {
    fn from(m: ProfessionUpdate) -> Self {
        Self::ProfessionUpdate(m)
    }
}

impl From<TradeskillRelearnCooldown> for AnyMessage {
    fn from(m: TradeskillRelearnCooldown) -> Self {
        Self::TradeskillRelearnCooldown(m)
    }
}

impl From<RealmTransferDestinations> for AnyMessage {
    fn from(m: RealmTransferDestinations) -> Self {
        Self::RealmTransferDestinations(m)
    }
}

impl From<VehiclePassengerAdded> for AnyMessage {
    fn from(m: VehiclePassengerAdded) -> Self {
        Self::VehiclePassengerAdded(m)
    }
}

impl From<PlayUnitVoiceSound> for AnyMessage {
    fn from(m: PlayUnitVoiceSound) -> Self {
        Self::PlayUnitVoiceSound(m)
    }
}

impl From<UnitAware> for AnyMessage {
    fn from(m: UnitAware) -> Self {
        Self::UnitAware(m)
    }
}

impl From<UnitCCStateSet> for AnyMessage {
    fn from(m: UnitCCStateSet) -> Self {
        Self::UnitCCStateSet(m)
    }
}

impl From<UnitCCStateRemove> for AnyMessage {
    fn from(m: UnitCCStateRemove) -> Self {
        Self::UnitCCStateRemove(m)
    }
}

impl From<UnitDisplayFlags> for AnyMessage {
    fn from(m: UnitDisplayFlags) -> Self {
        Self::UnitDisplayFlags(m)
    }
}

impl From<UnitDeathState> for AnyMessage {
    fn from(m: UnitDeathState) -> Self {
        Self::UnitDeathState(m)
    }
}

impl From<DuelAccepted> for AnyMessage {
    fn from(m: DuelAccepted) -> Self {
        Self::DuelAccepted(m)
    }
}

impl From<DuelFinished> for AnyMessage {
    fn from(m: DuelFinished) -> Self {
        Self::DuelFinished(m)
    }
}

impl From<DuelBegin> for AnyMessage {
    fn from(m: DuelBegin) -> Self {
        Self::DuelBegin(m)
    }
}

impl From<DuelRequest> for AnyMessage {
    fn from(m: DuelRequest) -> Self {
        Self::DuelRequest(m)
    }
}

impl From<UnitEvaded> for AnyMessage {
    fn from(m: UnitEvaded) -> Self {
        Self::UnitEvaded(m)
    }
}

impl From<UnitCombatState> for AnyMessage {
    fn from(m: UnitCombatState) -> Self {
        Self::UnitCombatState(m)
    }
}

impl From<UnitMountLink> for AnyMessage {
    fn from(m: UnitMountLink) -> Self {
        Self::UnitMountLink(m)
    }
}

impl From<LootOwnerCleared> for AnyMessage {
    fn from(m: LootOwnerCleared) -> Self {
        Self::LootOwnerCleared(m)
    }
}

impl From<LootRollChoiceNotice> for AnyMessage {
    fn from(m: LootRollChoiceNotice) -> Self {
        Self::LootRollChoiceNotice(m)
    }
}

impl From<LootRollResult> for AnyMessage {
    fn from(m: LootRollResult) -> Self {
        Self::LootRollResult(m)
    }
}

impl From<UnitDestroyedByEvent> for AnyMessage {
    fn from(m: UnitDestroyedByEvent) -> Self {
        Self::UnitDestroyedByEvent(m)
    }
}

impl From<LootItemNotice> for AnyMessage {
    fn from(m: LootItemNotice) -> Self {
        Self::LootItemNotice(m)
    }
}

impl From<UnitScanCreatureInfo> for AnyMessage {
    fn from(m: UnitScanCreatureInfo) -> Self {
        Self::UnitScanCreatureInfo(m)
    }
}

impl From<UnitScanState> for AnyMessage {
    fn from(m: UnitScanState) -> Self {
        Self::UnitScanState(m)
    }
}

impl From<UnitScanSpecimenSurvey> for AnyMessage {
    fn from(m: UnitScanSpecimenSurvey) -> Self {
        Self::UnitScanSpecimenSurvey(m)
    }
}

impl From<UnitScanFieldStudy> for AnyMessage {
    fn from(m: UnitScanFieldStudy) -> Self {
        Self::UnitScanFieldStudy(m)
    }
}

impl From<UnitSettlerImprovementInfo> for AnyMessage {
    fn from(m: UnitSettlerImprovementInfo) -> Self {
        Self::UnitSettlerImprovementInfo(m)
    }
}

impl From<SettlerHubValues> for AnyMessage {
    fn from(m: SettlerHubValues) -> Self {
        Self::SettlerHubValues(m)
    }
}

impl From<UnitPath> for AnyMessage {
    fn from(m: UnitPath) -> Self {
        Self::UnitPath(m)
    }
}

impl From<VehiclePassengerRemoved> for AnyMessage {
    fn from(m: VehiclePassengerRemoved) -> Self {
        Self::VehiclePassengerRemoved(m)
    }
}

impl From<UnitIndexedValue> for AnyMessage {
    fn from(m: UnitIndexedValue) -> Self {
        Self::UnitIndexedValue(m)
    }
}

impl From<UnitStealth> for AnyMessage {
    fn from(m: UnitStealth) -> Self {
        Self::UnitStealth(m)
    }
}

impl From<UnitUnaware> for AnyMessage {
    fn from(m: UnitUnaware) -> Self {
        Self::UnitUnaware(m)
    }
}

impl From<UnitModelUpdate> for AnyMessage {
    fn from(m: UnitModelUpdate) -> Self {
        Self::UnitModelUpdate(m)
    }
}

impl From<UnitTargetThreat> for AnyMessage {
    fn from(m: UnitTargetThreat) -> Self {
        Self::UnitTargetThreat(m)
    }
}

impl From<TargetThreatList> for AnyMessage {
    fn from(m: TargetThreatList) -> Self {
        Self::TargetThreatList(m)
    }
}

impl From<UnitThreatEntry> for AnyMessage {
    fn from(m: UnitThreatEntry) -> Self {
        Self::UnitThreatEntry(m)
    }
}

impl From<VendorItems> for AnyMessage {
    fn from(m: VendorItems) -> Self {
        Self::VendorItems(m)
    }
}

impl From<CostumeUnlockItemFromInventory> for AnyMessage {
    fn from(m: CostumeUnlockItemFromInventory) -> Self {
        Self::CostumeUnlockItemFromInventory(m)
    }
}

impl From<AbilityCharges> for AnyMessage {
    fn from(m: AbilityCharges) -> Self {
        Self::AbilityCharges(m)
    }
}

impl From<PlayerCounterUpdate> for AnyMessage {
    fn from(m: PlayerCounterUpdate) -> Self {
        Self::PlayerCounterUpdate(m)
    }
}

impl From<RewardProperties> for AnyMessage {
    fn from(m: RewardProperties) -> Self {
        Self::RewardProperties(m)
    }
}

impl From<PlayerHealth> for AnyMessage {
    fn from(m: PlayerHealth) -> Self {
        Self::PlayerHealth(m)
    }
}

impl From<UnitItemVisuals> for AnyMessage {
    fn from(m: UnitItemVisuals) -> Self {
        Self::UnitItemVisuals(m)
    }
}

impl From<UnitAffiliationUpdate> for AnyMessage {
    fn from(m: UnitAffiliationUpdate) -> Self {
        Self::UnitAffiliationUpdate(m)
    }
}

impl From<UnitStatFloat> for AnyMessage {
    fn from(m: UnitStatFloat) -> Self {
        Self::UnitStatFloat(m)
    }
}

impl From<UnitHealth> for AnyMessage {
    fn from(m: UnitHealth) -> Self {
        Self::UnitHealth(m)
    }
}

impl From<UnitStatInteger> for AnyMessage {
    fn from(m: UnitStatInteger) -> Self {
        Self::UnitStatInteger(m)
    }
}

impl From<UnitProperties> for AnyMessage {
    fn from(m: UnitProperties) -> Self {
        Self::UnitProperties(m)
    }
}

impl From<UnitPostureStateUpdate> for AnyMessage {
    fn from(m: UnitPostureStateUpdate) -> Self {
        Self::UnitPostureStateUpdate(m)
    }
}

impl From<UnitStatMax> for AnyMessage {
    fn from(m: UnitStatMax) -> Self {
        Self::UnitStatMax(m)
    }
}

impl From<ItemUseRequest> for AnyMessage {
    fn from(m: ItemUseRequest) -> Self {
        Self::ItemUseRequest(m)
    }
}

impl From<AccountCurrencyList> for AnyMessage {
    fn from(m: AccountCurrencyList) -> Self {
        Self::AccountCurrencyList(m)
    }
}

impl From<AccountCurrencyUpdate> for AnyMessage {
    fn from(m: AccountCurrencyUpdate) -> Self {
        Self::AccountCurrencyUpdate(m)
    }
}

impl From<AccountItemList> for AnyMessage {
    fn from(m: AccountItemList) -> Self {
        Self::AccountItemList(m)
    }
}

impl From<DailyLoginRewardState> for AnyMessage {
    fn from(m: DailyLoginRewardState) -> Self {
        Self::DailyLoginRewardState(m)
    }
}

impl From<AccountOperationResults> for AnyMessage {
    fn from(m: AccountOperationResults) -> Self {
        Self::AccountOperationResults(m)
    }
}

impl From<AccountEntitlementUpdate> for AnyMessage {
    fn from(m: AccountEntitlementUpdate) -> Self {
        Self::AccountEntitlementUpdate(m)
    }
}

impl From<AccountItemAdd> for AnyMessage {
    fn from(m: AccountItemAdd) -> Self {
        Self::AccountItemAdd(m)
    }
}

impl From<AccountPendingItemAdd> for AnyMessage {
    fn from(m: AccountPendingItemAdd) -> Self {
        Self::AccountPendingItemAdd(m)
    }
}

impl From<AccountPendingItemsClear> for AnyMessage {
    fn from(m: AccountPendingItemsClear) -> Self {
        Self::AccountPendingItemsClear(m)
    }
}

impl From<AccountPendingItemsList> for AnyMessage {
    fn from(m: AccountPendingItemsList) -> Self {
        Self::AccountPendingItemsList(m)
    }
}

impl From<AccountItemRemove> for AnyMessage {
    fn from(m: AccountItemRemove) -> Self {
        Self::AccountItemRemove(m)
    }
}

impl From<AccountPendingItemGroupRemove> for AnyMessage {
    fn from(m: AccountPendingItemGroupRemove) -> Self {
        Self::AccountPendingItemGroupRemove(m)
    }
}

impl From<AccountTier> for AnyMessage {
    fn from(m: AccountTier) -> Self {
        Self::AccountTier(m)
    }
}

impl From<StoreCatalogReady> for AnyMessage {
    fn from(m: StoreCatalogReady) -> Self {
        Self::StoreCatalogReady(m)
    }
}

impl From<StoreCatalogHeader> for AnyMessage {
    fn from(m: StoreCatalogHeader) -> Self {
        Self::StoreCatalogHeader(m)
    }
}

impl From<StoreCatalogUpdated> for AnyMessage {
    fn from(m: StoreCatalogUpdated) -> Self {
        Self::StoreCatalogUpdated(m)
    }
}

impl From<StoreCatalogOffers> for AnyMessage {
    fn from(m: StoreCatalogOffers) -> Self {
        Self::StoreCatalogOffers(m)
    }
}

impl From<StorePurchaseOfferResult> for AnyMessage {
    fn from(m: StorePurchaseOfferResult) -> Self {
        Self::StorePurchaseOfferResult(m)
    }
}

impl From<StoreGiftOfferResult> for AnyMessage {
    fn from(m: StoreGiftOfferResult) -> Self {
        Self::StoreGiftOfferResult(m)
    }
}

impl From<StorePurchaseHistory> for AnyMessage {
    fn from(m: StorePurchaseHistory) -> Self {
        Self::StorePurchaseHistory(m)
    }
}

impl From<MovementSendIntervalUpdate> for AnyMessage {
    fn from(m: MovementSendIntervalUpdate) -> Self {
        Self::MovementSendIntervalUpdate(m)
    }
}

impl From<CancelCommodityOrder> for AnyMessage {
    fn from(m: CancelCommodityOrder) -> Self {
        Self::CancelCommodityOrder(m)
    }
}

impl From<CancelItemAuction> for AnyMessage {
    fn from(m: CancelItemAuction) -> Self {
        Self::CancelItemAuction(m)
    }
}

impl From<ChallengeSharedPrompt> for AnyMessage {
    fn from(m: ChallengeSharedPrompt) -> Self {
        Self::ChallengeSharedPrompt(m)
    }
}

impl From<ChallengeShareTimedOut> for AnyMessage {
    fn from(m: ChallengeShareTimedOut) -> Self {
        Self::ChallengeShareTimedOut(m)
    }
}

impl From<LootMasterAssign> for AnyMessage {
    fn from(m: LootMasterAssign) -> Self {
        Self::LootMasterAssign(m)
    }
}

impl From<ItemCharges> for AnyMessage {
    fn from(m: ItemCharges) -> Self {
        Self::ItemCharges(m)
    }
}

impl From<HideInstanceGameModeDialog> for AnyMessage {
    fn from(m: HideInstanceGameModeDialog) -> Self {
        Self::HideInstanceGameModeDialog(m)
    }
}

impl From<ElderPointsLimitReached> for AnyMessage {
    fn from(m: ElderPointsLimitReached) -> Self {
        Self::ElderPointsLimitReached(m)
    }
}

impl From<CountdownTimer> for AnyMessage {
    fn from(m: CountdownTimer) -> Self {
        Self::CountdownTimer(m)
    }
}

impl From<GalacticArchiveReset> for AnyMessage {
    fn from(m: GalacticArchiveReset) -> Self {
        Self::GalacticArchiveReset(m)
    }
}

impl From<GalacticArchiveUnlockRequest> for AnyMessage {
    fn from(m: GalacticArchiveUnlockRequest) -> Self {
        Self::GalacticArchiveUnlockRequest(m)
    }
}

impl From<GalacticArchiveArticleUpdate> for AnyMessage {
    fn from(m: GalacticArchiveArticleUpdate) -> Self {
        Self::GalacticArchiveArticleUpdate(m)
    }
}

impl From<GalacticArchiveSetViewed> for AnyMessage {
    fn from(m: GalacticArchiveSetViewed) -> Self {
        Self::GalacticArchiveSetViewed(m)
    }
}

impl From<ShowGuildHolomark> for AnyMessage {
    fn from(m: ShowGuildHolomark) -> Self {
        Self::ShowGuildHolomark(m)
    }
}

impl From<SetPlayerPreferenceOption> for AnyMessage {
    fn from(m: SetPlayerPreferenceOption) -> Self {
        Self::SetPlayerPreferenceOption(m)
    }
}

impl From<QuestObjectiveLocationUpdate> for AnyMessage {
    fn from(m: QuestObjectiveLocationUpdate) -> Self {
        Self::QuestObjectiveLocationUpdate(m)
    }
}

impl From<PublicEventLiveStatsUpdate> for AnyMessage {
    fn from(m: PublicEventLiveStatsUpdate) -> Self {
        Self::PublicEventLiveStatsUpdate(m)
    }
}

impl From<PublicEventLocationUpdate> for AnyMessage {
    fn from(m: PublicEventLocationUpdate) -> Self {
        Self::PublicEventLocationUpdate(m)
    }
}

impl From<PublicEventObjectiveSecondaryUpdate> for AnyMessage {
    fn from(m: PublicEventObjectiveSecondaryUpdate) -> Self {
        Self::PublicEventObjectiveSecondaryUpdate(m)
    }
}

impl From<PublicEventObjectiveRegionUpdate> for AnyMessage {
    fn from(m: PublicEventObjectiveRegionUpdate) -> Self {
        Self::PublicEventObjectiveRegionUpdate(m)
    }
}

impl From<PublicEventTeamChange> for AnyMessage {
    fn from(m: PublicEventTeamChange) -> Self {
        Self::PublicEventTeamChange(m)
    }
}

impl From<PveRatingUpdate> for AnyMessage {
    fn from(m: PveRatingUpdate) -> Self {
        Self::PveRatingUpdate(m)
    }
}

impl From<PvpFlagCooldownClear> for AnyMessage {
    fn from(m: PvpFlagCooldownClear) -> Self {
        Self::PvpFlagCooldownClear(m)
    }
}

impl From<PvpFlagCooldownSet> for AnyMessage {
    fn from(m: PvpFlagCooldownSet) -> Self {
        Self::PvpFlagCooldownSet(m)
    }
}

impl From<PvpRatingSnapshot> for AnyMessage {
    fn from(m: PvpRatingSnapshot) -> Self {
        Self::PvpRatingSnapshot(m)
    }
}

impl From<RapidTransportRequest> for AnyMessage {
    fn from(m: RapidTransportRequest) -> Self {
        Self::RapidTransportRequest(m)
    }
}

impl From<CommitCharacterCustomization> for AnyMessage {
    fn from(m: CommitCharacterCustomization) -> Self {
        Self::CommitCharacterCustomization(m)
    }
}

impl From<RepairItemCompleted> for AnyMessage {
    fn from(m: RepairItemCompleted) -> Self {
        Self::RepairItemCompleted(m)
    }
}

impl From<ResetSingleInstance> for AnyMessage {
    fn from(m: ResetSingleInstance) -> Self {
        Self::ResetSingleInstance(m)
    }
}

impl From<ShowInstanceRestrictedDialog> for AnyMessage {
    fn from(m: ShowInstanceRestrictedDialog) -> Self {
        Self::ShowInstanceRestrictedDialog(m)
    }
}

impl From<SetClassInnateAbilityIndex> for AnyMessage {
    fn from(m: SetClassInnateAbilityIndex) -> Self {
        Self::SetClassInnateAbilityIndex(m)
    }
}

impl From<PlayerPhaseMasks> for AnyMessage {
    fn from(m: PlayerPhaseMasks) -> Self {
        Self::PlayerPhaseMasks(m)
    }
}

impl From<QuestWorldStateUpdate> for AnyMessage {
    fn from(m: QuestWorldStateUpdate) -> Self {
        Self::QuestWorldStateUpdate(m)
    }
}

impl From<TogglePvpFlags> for AnyMessage {
    fn from(m: TogglePvpFlags) -> Self {
        Self::TogglePvpFlags(m)
    }
}

impl From<PlayAlertSound> for AnyMessage {
    fn from(m: PlayAlertSound) -> Self {
        Self::PlayAlertSound(m)
    }
}

impl From<ActivateToggledSpell> for AnyMessage {
    fn from(m: ActivateToggledSpell) -> Self {
        Self::ActivateToggledSpell(m)
    }
}

impl From<Sprint> for AnyMessage {
    fn from(m: Sprint) -> Self {
        Self::Sprint(m)
    }
}

impl From<UnitTaggedByMe> for AnyMessage {
    fn from(m: UnitTaggedByMe) -> Self {
        Self::UnitTaggedByMe(m)
    }
}

impl From<ElderPointsGained> for AnyMessage {
    fn from(m: ElderPointsGained) -> Self {
        Self::ElderPointsGained(m)
    }
}

impl From<VanityPetUnlocked> for AnyMessage {
    fn from(m: VanityPetUnlocked) -> Self {
        Self::VanityPetUnlocked(m)
    }
}

impl From<PlayerPrimeLevels> for AnyMessage {
    fn from(m: PlayerPrimeLevels) -> Self {
        Self::PlayerPrimeLevels(m)
    }
}

impl From<ChatChannelJoinRequest> for AnyMessage {
    fn from(m: ChatChannelJoinRequest) -> Self {
        Self::ChatChannelJoinRequest(m)
    }
}

impl From<ChatChannelKick> for AnyMessage {
    fn from(m: ChatChannelKick) -> Self {
        Self::ChatChannelKick(m)
    }
}

impl From<ChatChannelLeave> for AnyMessage {
    fn from(m: ChatChannelLeave) -> Self {
        Self::ChatChannelLeave(m)
    }
}

impl From<ChatChannelSetModerator> for AnyMessage {
    fn from(m: ChatChannelSetModerator) -> Self {
        Self::ChatChannelSetModerator(m)
    }
}

impl From<ChatChannelSetMute> for AnyMessage {
    fn from(m: ChatChannelSetMute) -> Self {
        Self::ChatChannelSetMute(m)
    }
}

impl From<ChatChannelPassOwner> for AnyMessage {
    fn from(m: ChatChannelPassOwner) -> Self {
        Self::ChatChannelPassOwner(m)
    }
}

impl From<ChatChannelSetPassword> for AnyMessage {
    fn from(m: ChatChannelSetPassword) -> Self {
        Self::ChatChannelSetPassword(m)
    }
}

impl From<ChatChannelRequestMembers> for AnyMessage {
    fn from(m: ChatChannelRequestMembers) -> Self {
        Self::ChatChannelRequestMembers(m)
    }
}

impl From<PetFlairCleared> for AnyMessage {
    fn from(m: PetFlairCleared) -> Self {
        Self::PetFlairCleared(m)
    }
}

impl From<ClientEventTelemetry> for AnyMessage {
    fn from(m: ClientEventTelemetry) -> Self {
        Self::ClientEventTelemetry(m)
    }
}

impl From<ClientDiagnosticReport> for AnyMessage {
    fn from(m: ClientDiagnosticReport) -> Self {
        Self::ClientDiagnosticReport(m)
    }
}

impl From<ClientRenderProfilerStats> for AnyMessage {
    fn from(m: ClientRenderProfilerStats) -> Self {
        Self::ClientRenderProfilerStats(m)
    }
}

impl From<NetworkBandwidthStats> for AnyMessage {
    fn from(m: NetworkBandwidthStats) -> Self {
        Self::NetworkBandwidthStats(m)
    }
}

impl From<ClientFramePerformanceStats> for AnyMessage {
    fn from(m: ClientFramePerformanceStats) -> Self {
        Self::ClientFramePerformanceStats(m)
    }
}

impl From<SetClientOptionFlags> for AnyMessage {
    fn from(m: SetClientOptionFlags) -> Self {
        Self::SetClientOptionFlags(m)
    }
}

impl From<SetCombatLogDisableFlags> for AnyMessage {
    fn from(m: SetCombatLogDisableFlags) -> Self {
        Self::SetCombatLogDisableFlags(m)
    }
}

impl From<CommodityOrderFilledPartial> for AnyMessage {
    fn from(m: CommodityOrderFilledPartial) -> Self {
        Self::CommodityOrderFilledPartial(m)
    }
}

impl From<CommodityOrderRemoved> for AnyMessage {
    fn from(m: CommodityOrderRemoved) -> Self {
        Self::CommodityOrderRemoved(m)
    }
}

impl From<CommodityInfoResults> for AnyMessage {
    fn from(m: CommodityInfoResults) -> Self {
        Self::CommodityInfoResults(m)
    }
}

impl From<CommunityRenameResult> for AnyMessage {
    fn from(m: CommunityRenameResult) -> Self {
        Self::CommunityRenameResult(m)
    }
}

impl From<ContractGoodQualityChanged> for AnyMessage {
    fn from(m: ContractGoodQualityChanged) -> Self {
        Self::ContractGoodQualityChanged(m)
    }
}

impl From<CostumeItemUnlockBatchResult> for AnyMessage {
    fn from(m: CostumeItemUnlockBatchResult) -> Self {
        Self::CostumeItemUnlockBatchResult(m)
    }
}

impl From<UnitVisualEffects> for AnyMessage {
    fn from(m: UnitVisualEffects) -> Self {
        Self::UnitVisualEffects(m)
    }
}

impl From<UnitVisualEffect> for AnyMessage {
    fn from(m: UnitVisualEffect) -> Self {
        Self::UnitVisualEffect(m)
    }
}

impl From<UnitVisualGroup> for AnyMessage {
    fn from(m: UnitVisualGroup) -> Self {
        Self::UnitVisualGroup(m)
    }
}

impl From<CancelCREDDOrder> for AnyMessage {
    fn from(m: CancelCREDDOrder) -> Self {
        Self::CancelCREDDOrder(m)
    }
}

impl From<RequestCREDDExchangeInfo> for AnyMessage {
    fn from(m: RequestCREDDExchangeInfo) -> Self {
        Self::RequestCREDDExchangeInfo(m)
    }
}

impl From<CustomerSurveyRequest> for AnyMessage {
    fn from(m: CustomerSurveyRequest) -> Self {
        Self::CustomerSurveyRequest(m)
    }
}

impl From<CustomerSurveySendResult> for AnyMessage {
    fn from(m: CustomerSurveySendResult) -> Self {
        Self::CustomerSurveySendResult(m)
    }
}

impl From<FriendshipAccountAddByEmail> for AnyMessage {
    fn from(m: FriendshipAccountAddByEmail) -> Self {
        Self::FriendshipAccountAddByEmail(m)
    }
}

impl From<FriendshipAccountAddByUpgrade> for AnyMessage {
    fn from(m: FriendshipAccountAddByUpgrade) -> Self {
        Self::FriendshipAccountAddByUpgrade(m)
    }
}

impl From<FriendshipAccountCharacterOnlineUpdate> for AnyMessage {
    fn from(m: FriendshipAccountCharacterOnlineUpdate) -> Self {
        Self::FriendshipAccountCharacterOnlineUpdate(m)
    }
}

impl From<FriendshipAccountCharacterOffline> for AnyMessage {
    fn from(m: FriendshipAccountCharacterOffline) -> Self {
        Self::FriendshipAccountCharacterOffline(m)
    }
}

impl From<FriendshipSetPublicDisplayName> for AnyMessage {
    fn from(m: FriendshipSetPublicDisplayName) -> Self {
        Self::FriendshipSetPublicDisplayName(m)
    }
}

impl From<FriendshipAccountDisplayNameUpdate> for AnyMessage {
    fn from(m: FriendshipAccountDisplayNameUpdate) -> Self {
        Self::FriendshipAccountDisplayNameUpdate(m)
    }
}

impl From<FriendshipAccountSetPrivateData> for AnyMessage {
    fn from(m: FriendshipAccountSetPrivateData) -> Self {
        Self::FriendshipAccountSetPrivateData(m)
    }
}

impl From<FriendshipSetIgnoreStrangerInvites> for AnyMessage {
    fn from(m: FriendshipSetIgnoreStrangerInvites) -> Self {
        Self::FriendshipSetIgnoreStrangerInvites(m)
    }
}

impl From<FriendshipAccountInvitesSnapshot> for AnyMessage {
    fn from(m: FriendshipAccountInvitesSnapshot) -> Self {
        Self::FriendshipAccountInvitesSnapshot(m)
    }
}

impl From<FriendshipAccountInviteRemoved> for AnyMessage {
    fn from(m: FriendshipAccountInviteRemoved) -> Self {
        Self::FriendshipAccountInviteRemoved(m)
    }
}

impl From<FriendshipAccountInviteRespond> for AnyMessage {
    fn from(m: FriendshipAccountInviteRespond) -> Self {
        Self::FriendshipAccountInviteRespond(m)
    }
}

impl From<FriendshipAccountInviteMarkSeen> for AnyMessage {
    fn from(m: FriendshipAccountInviteMarkSeen) -> Self {
        Self::FriendshipAccountInviteMarkSeen(m)
    }
}

impl From<FriendshipAccountFriendsSnapshot> for AnyMessage {
    fn from(m: FriendshipAccountFriendsSnapshot) -> Self {
        Self::FriendshipAccountFriendsSnapshot(m)
    }
}

impl From<FriendshipAccountLocationUpdate> for AnyMessage {
    fn from(m: FriendshipAccountLocationUpdate) -> Self {
        Self::FriendshipAccountLocationUpdate(m)
    }
}

impl From<FriendshipAccountPersonalFlagsUpdate> for AnyMessage {
    fn from(m: FriendshipAccountPersonalFlagsUpdate) -> Self {
        Self::FriendshipAccountPersonalFlagsUpdate(m)
    }
}

impl From<FriendshipAccountPersonalStatusSnapshot> for AnyMessage {
    fn from(m: FriendshipAccountPersonalStatusSnapshot) -> Self {
        Self::FriendshipAccountPersonalStatusSnapshot(m)
    }
}

impl From<FriendshipSetAccountPresenceState> for AnyMessage {
    fn from(m: FriendshipSetAccountPresenceState) -> Self {
        Self::FriendshipSetAccountPresenceState(m)
    }
}

impl From<FriendshipAccountPresenceUpdate> for AnyMessage {
    fn from(m: FriendshipAccountPresenceUpdate) -> Self {
        Self::FriendshipAccountPresenceUpdate(m)
    }
}

impl From<FriendshipSetPublicNote> for AnyMessage {
    fn from(m: FriendshipSetPublicNote) -> Self {
        Self::FriendshipSetPublicNote(m)
    }
}

impl From<FriendshipAccountPublicNoteUpdate> for AnyMessage {
    fn from(m: FriendshipAccountPublicNoteUpdate) -> Self {
        Self::FriendshipAccountPublicNoteUpdate(m)
    }
}

impl From<FriendshipAccountPrivateNoteUpdate> for AnyMessage {
    fn from(m: FriendshipAccountPrivateNoteUpdate) -> Self {
        Self::FriendshipAccountPrivateNoteUpdate(m)
    }
}

impl From<FriendshipAccountRemove> for AnyMessage {
    fn from(m: FriendshipAccountRemove) -> Self {
        Self::FriendshipAccountRemove(m)
    }
}

impl From<FriendshipAccountRemoved> for AnyMessage {
    fn from(m: FriendshipAccountRemoved) -> Self {
        Self::FriendshipAccountRemoved(m)
    }
}

impl From<FriendshipAccountLastOnlineUpdate> for AnyMessage {
    fn from(m: FriendshipAccountLastOnlineUpdate) -> Self {
        Self::FriendshipAccountLastOnlineUpdate(m)
    }
}

impl From<FriendshipAccountCharacterLevelUpdate> for AnyMessage {
    fn from(m: FriendshipAccountCharacterLevelUpdate) -> Self {
        Self::FriendshipAccountCharacterLevelUpdate(m)
    }
}

impl From<FriendshipSetAutoResponseMessages> for AnyMessage {
    fn from(m: FriendshipSetAutoResponseMessages) -> Self {
        Self::FriendshipSetAutoResponseMessages(m)
    }
}

impl From<FriendshipGetLocationsRequest> for AnyMessage {
    fn from(m: FriendshipGetLocationsRequest) -> Self {
        Self::FriendshipGetLocationsRequest(m)
    }
}

impl From<FriendshipLocationsResponse> for AnyMessage {
    fn from(m: FriendshipLocationsResponse) -> Self {
        Self::FriendshipLocationsResponse(m)
    }
}

impl From<FriendshipCharacterLevelUpdate> for AnyMessage {
    fn from(m: FriendshipCharacterLevelUpdate) -> Self {
        Self::FriendshipCharacterLevelUpdate(m)
    }
}

impl From<FriendshipSetNoteByIdentity> for AnyMessage {
    fn from(m: FriendshipSetNoteByIdentity) -> Self {
        Self::FriendshipSetNoteByIdentity(m)
    }
}

impl From<FriendshipSetNoteByName> for AnyMessage {
    fn from(m: FriendshipSetNoteByName) -> Self {
        Self::FriendshipSetNoteByName(m)
    }
}

impl From<FriendshipNoteUpdated> for AnyMessage {
    fn from(m: FriendshipNoteUpdated) -> Self {
        Self::FriendshipNoteUpdated(m)
    }
}

impl From<FriendshipTypeUpdated> for AnyMessage {
    fn from(m: FriendshipTypeUpdated) -> Self {
        Self::FriendshipTypeUpdated(m)
    }
}

impl From<ServerConsoleCommand> for AnyMessage {
    fn from(m: ServerConsoleCommand) -> Self {
        Self::ServerConsoleCommand(m)
    }
}

impl From<RequestCommodityInfo> for AnyMessage {
    fn from(m: RequestCommodityInfo) -> Self {
        Self::RequestCommodityInfo(m)
    }
}

impl From<RequestCREDDHistory> for AnyMessage {
    fn from(m: RequestCREDDHistory) -> Self {
        Self::RequestCREDDHistory(m)
    }
}

impl From<RequestOwnedCommodityOrders> for AnyMessage {
    fn from(m: RequestOwnedCommodityOrders) -> Self {
        Self::RequestOwnedCommodityOrders(m)
    }
}

impl From<RequestOwnedItemAuctions> for AnyMessage {
    fn from(m: RequestOwnedItemAuctions) -> Self {
        Self::RequestOwnedItemAuctions(m)
    }
}

impl From<GiftPendingItemGroupToAccount> for AnyMessage {
    fn from(m: GiftPendingItemGroupToAccount) -> Self {
        Self::GiftPendingItemGroupToAccount(m)
    }
}

impl From<GiftPendingItemGroupToCharacter> for AnyMessage {
    fn from(m: GiftPendingItemGroupToCharacter) -> Self {
        Self::GiftPendingItemGroupToCharacter(m)
    }
}

impl From<ConfirmPartialUnlockRequest> for AnyMessage {
    fn from(m: ConfirmPartialUnlockRequest) -> Self {
        Self::ConfirmPartialUnlockRequest(m)
    }
}

impl From<GroupGotoInstance> for AnyMessage {
    fn from(m: GroupGotoInstance) -> Self {
        Self::GroupGotoInstance(m)
    }
}

impl From<GroupInstanceDifficultyChanged> for AnyMessage {
    fn from(m: GroupInstanceDifficultyChanged) -> Self {
        Self::GroupInstanceDifficultyChanged(m)
    }
}

impl From<GroupJoinRequest> for AnyMessage {
    fn from(m: GroupJoinRequest) -> Self {
        Self::GroupJoinRequest(m)
    }
}

impl From<GroupJoinRequested> for AnyMessage {
    fn from(m: GroupJoinRequested) -> Self {
        Self::GroupJoinRequested(m)
    }
}

impl From<GroupLeaderPhaseChanged> for AnyMessage {
    fn from(m: GroupLeaderPhaseChanged) -> Self {
        Self::GroupLeaderPhaseChanged(m)
    }
}

impl From<GroupMemberMatchPenalties> for AnyMessage {
    fn from(m: GroupMemberMatchPenalties) -> Self {
        Self::GroupMemberMatchPenalties(m)
    }
}

impl From<GroupMentorAreaDialogClosed> for AnyMessage {
    fn from(m: GroupMentorAreaDialogClosed) -> Self {
        Self::GroupMentorAreaDialogClosed(m)
    }
}

impl From<GroupCancelMentoring> for AnyMessage {
    fn from(m: GroupCancelMentoring) -> Self {
        Self::GroupCancelMentoring(m)
    }
}

impl From<GroupAcceptMentoring> for AnyMessage {
    fn from(m: GroupAcceptMentoring) -> Self {
        Self::GroupAcceptMentoring(m)
    }
}

impl From<GroupReferral> for AnyMessage {
    fn from(m: GroupReferral) -> Self {
        Self::GroupReferral(m)
    }
}

impl From<GroupRequestResponse> for AnyMessage {
    fn from(m: GroupRequestResponse) -> Self {
        Self::GroupRequestResponse(m)
    }
}

impl From<GroupRequestResult> for AnyMessage {
    fn from(m: GroupRequestResult) -> Self {
        Self::GroupRequestResult(m)
    }
}

impl From<GroupSetMemberOrder> for AnyMessage {
    fn from(m: GroupSetMemberOrder) -> Self {
        Self::GroupSetMemberOrder(m)
    }
}

impl From<GroupMaxSizeChanged> for AnyMessage {
    fn from(m: GroupMaxSizeChanged) -> Self {
        Self::GroupMaxSizeChanged(m)
    }
}

impl From<GroupSwapMemberOrder> for AnyMessage {
    fn from(m: GroupSwapMemberOrder) -> Self {
        Self::GroupSwapMemberOrder(m)
    }
}

impl From<GroupMemberPrimeLevels> for AnyMessage {
    fn from(m: GroupMemberPrimeLevels) -> Self {
        Self::GroupMemberPrimeLevels(m)
    }
}

impl From<GuildBankItemAdded> for AnyMessage {
    fn from(m: GuildBankItemAdded) -> Self {
        Self::GuildBankItemAdded(m)
    }
}

impl From<GuildBankItemRemoved> for AnyMessage {
    fn from(m: GuildBankItemRemoved) -> Self {
        Self::GuildBankItemRemoved(m)
    }
}

impl From<GuildBankMoveItem> for AnyMessage {
    fn from(m: GuildBankMoveItem) -> Self {
        Self::GuildBankMoveItem(m)
    }
}

impl From<GuildBankTransferItem> for AnyMessage {
    fn from(m: GuildBankTransferItem) -> Self {
        Self::GuildBankTransferItem(m)
    }
}

impl From<GuildBankItemStackUpdate> for AnyMessage {
    fn from(m: GuildBankItemStackUpdate) -> Self {
        Self::GuildBankItemStackUpdate(m)
    }
}

impl From<GuildBankOpenTab> for AnyMessage {
    fn from(m: GuildBankOpenTab) -> Self {
        Self::GuildBankOpenTab(m)
    }
}

impl From<GuildBankTabCountUpdate> for AnyMessage {
    fn from(m: GuildBankTabCountUpdate) -> Self {
        Self::GuildBankTabCountUpdate(m)
    }
}

impl From<GuildBankTabNamesUpdate> for AnyMessage {
    fn from(m: GuildBankTabNamesUpdate) -> Self {
        Self::GuildBankTabNamesUpdate(m)
    }
}

impl From<GuildBankTabSnapshot> for AnyMessage {
    fn from(m: GuildBankTabSnapshot) -> Self {
        Self::GuildBankTabSnapshot(m)
    }
}

impl From<GuildClassificationUpdate> for AnyMessage {
    fn from(m: GuildClassificationUpdate) -> Self {
        Self::GuildClassificationUpdate(m)
    }
}

impl From<GuildCreate> for AnyMessage {
    fn from(m: GuildCreate) -> Self {
        Self::GuildCreate(m)
    }
}

impl From<GuildEventLogAdded> for AnyMessage {
    fn from(m: GuildEventLogAdded) -> Self {
        Self::GuildEventLogAdded(m)
    }
}

impl From<GuildEventLogList> for AnyMessage {
    fn from(m: GuildEventLogList) -> Self {
        Self::GuildEventLogList(m)
    }
}

impl From<GuildEventLogRemoved> for AnyMessage {
    fn from(m: GuildEventLogRemoved) -> Self {
        Self::GuildEventLogRemoved(m)
    }
}

impl From<GuildFlagsUpdate> for AnyMessage {
    fn from(m: GuildFlagsUpdate) -> Self {
        Self::GuildFlagsUpdate(m)
    }
}

impl From<GuildCurrencyAndInfluenceUpdate> for AnyMessage {
    fn from(m: GuildCurrencyAndInfluenceUpdate) -> Self {
        Self::GuildCurrencyAndInfluenceUpdate(m)
    }
}

impl From<GuildInfoMessageUpdate> for AnyMessage {
    fn from(m: GuildInfoMessageUpdate) -> Self {
        Self::GuildInfoMessageUpdate(m)
    }
}

impl From<GuildInviteRespond> for AnyMessage {
    fn from(m: GuildInviteRespond) -> Self {
        Self::GuildInviteRespond(m)
    }
}

impl From<GuildInviteNotify> for AnyMessage {
    fn from(m: GuildInviteNotify) -> Self {
        Self::GuildInviteNotify(m)
    }
}

impl From<GuildJoined> for AnyMessage {
    fn from(m: GuildJoined) -> Self {
        Self::GuildJoined(m)
    }
}

impl From<GuildLeft> for AnyMessage {
    fn from(m: GuildLeft) -> Self {
        Self::GuildLeft(m)
    }
}

impl From<GuildSnapshot> for AnyMessage {
    fn from(m: GuildSnapshot) -> Self {
        Self::GuildSnapshot(m)
    }
}

impl From<GuildRecruitmentAvailabilityUpdate> for AnyMessage {
    fn from(m: GuildRecruitmentAvailabilityUpdate) -> Self {
        Self::GuildRecruitmentAvailabilityUpdate(m)
    }
}

impl From<GuildRosterBatch> for AnyMessage {
    fn from(m: GuildRosterBatch) -> Self {
        Self::GuildRosterBatch(m)
    }
}

impl From<GuildBankWithdrawUpdate> for AnyMessage {
    fn from(m: GuildBankWithdrawUpdate) -> Self {
        Self::GuildBankWithdrawUpdate(m)
    }
}

impl From<GuildMemberRemoved> for AnyMessage {
    fn from(m: GuildMemberRemoved) -> Self {
        Self::GuildMemberRemoved(m)
    }
}

impl From<GuildMemberUpdated> for AnyMessage {
    fn from(m: GuildMemberUpdated) -> Self {
        Self::GuildMemberUpdated(m)
    }
}

impl From<GuildMessageOfTheDayUpdate> for AnyMessage {
    fn from(m: GuildMessageOfTheDayUpdate) -> Self {
        Self::GuildMessageOfTheDayUpdate(m)
    }
}

impl From<GuildModifyStandard> for AnyMessage {
    fn from(m: GuildModifyStandard) -> Self {
        Self::GuildModifyStandard(m)
    }
}

impl From<GuildBankTransferMoney> for AnyMessage {
    fn from(m: GuildBankTransferMoney) -> Self {
        Self::GuildBankTransferMoney(m)
    }
}

impl From<GuildNameplateChange> for AnyMessage {
    fn from(m: GuildNameplateChange) -> Self {
        Self::GuildNameplateChange(m)
    }
}

impl From<UnitGuildNameplateChanged> for AnyMessage {
    fn from(m: UnitGuildNameplateChanged) -> Self {
        Self::UnitGuildNameplateChanged(m)
    }
}

impl From<GuildRenamed> for AnyMessage {
    fn from(m: GuildRenamed) -> Self {
        Self::GuildRenamed(m)
    }
}

impl From<GuildOperation> for AnyMessage {
    fn from(m: GuildOperation) -> Self {
        Self::GuildOperation(m)
    }
}

impl From<GuildActivatePerk> for AnyMessage {
    fn from(m: GuildActivatePerk) -> Self {
        Self::GuildActivatePerk(m)
    }
}

impl From<GuildRenameBankTab> for AnyMessage {
    fn from(m: GuildRenameBankTab) -> Self {
        Self::GuildRenameBankTab(m)
    }
}

impl From<GuildPerkActivated> for AnyMessage {
    fn from(m: GuildPerkActivated) -> Self {
        Self::GuildPerkActivated(m)
    }
}

impl From<GuildPerkDeactivated> for AnyMessage {
    fn from(m: GuildPerkDeactivated) -> Self {
        Self::GuildPerkDeactivated(m)
    }
}

impl From<GuildPerkUnlocked> for AnyMessage {
    fn from(m: GuildPerkUnlocked) -> Self {
        Self::GuildPerkUnlocked(m)
    }
}

impl From<GuildPvpStatsUpdate> for AnyMessage {
    fn from(m: GuildPvpStatsUpdate) -> Self {
        Self::GuildPvpStatsUpdate(m)
    }
}

impl From<GuildQueueStateChanged> for AnyMessage {
    fn from(m: GuildQueueStateChanged) -> Self {
        Self::GuildQueueStateChanged(m)
    }
}

impl From<GuildRanksUpdate> for AnyMessage {
    fn from(m: GuildRanksUpdate) -> Self {
        Self::GuildRanksUpdate(m)
    }
}

impl From<GuildResult> for AnyMessage {
    fn from(m: GuildResult) -> Self {
        Self::GuildResult(m)
    }
}

impl From<GuildBankResult> for AnyMessage {
    fn from(m: GuildBankResult) -> Self {
        Self::GuildBankResult(m)
    }
}

impl From<GuildSetStandard> for AnyMessage {
    fn from(m: GuildSetStandard) -> Self {
        Self::GuildSetStandard(m)
    }
}

impl From<GuildStandardChanged> for AnyMessage {
    fn from(m: GuildStandardChanged) -> Self {
        Self::GuildStandardChanged(m)
    }
}

impl From<UnitGuildMembershipsUpdate> for AnyMessage {
    fn from(m: UnitGuildMembershipsUpdate) -> Self {
        Self::UnitGuildMembershipsUpdate(m)
    }
}

impl From<ICCommJoinChannelRequest> for AnyMessage {
    fn from(m: ICCommJoinChannelRequest) -> Self {
        Self::ICCommJoinChannelRequest(m)
    }
}

impl From<ICCommJoinResult> for AnyMessage {
    fn from(m: ICCommJoinResult) -> Self {
        Self::ICCommJoinResult(m)
    }
}

impl From<ICCommChannelJoined> for AnyMessage {
    fn from(m: ICCommChannelJoined) -> Self {
        Self::ICCommChannelJoined(m)
    }
}

impl From<ICCommLeaveChannel> for AnyMessage {
    fn from(m: ICCommLeaveChannel) -> Self {
        Self::ICCommLeaveChannel(m)
    }
}

impl From<ICCommChannelLeft> for AnyMessage {
    fn from(m: ICCommChannelLeft) -> Self {
        Self::ICCommChannelLeft(m)
    }
}

impl From<ICCommSendMessage> for AnyMessage {
    fn from(m: ICCommSendMessage) -> Self {
        Self::ICCommSendMessage(m)
    }
}

impl From<ICCommSendMessageResult> for AnyMessage {
    fn from(m: ICCommSendMessageResult) -> Self {
        Self::ICCommSendMessageResult(m)
    }
}

impl From<ICCommThrottledNotify> for AnyMessage {
    fn from(m: ICCommThrottledNotify) -> Self {
        Self::ICCommThrottledNotify(m)
    }
}

impl From<ICCommChannelMessage> for AnyMessage {
    fn from(m: ICCommChannelMessage) -> Self {
        Self::ICCommChannelMessage(m)
    }
}

impl From<InstanceSetBusy> for AnyMessage {
    fn from(m: InstanceSetBusy) -> Self {
        Self::InstanceSetBusy(m)
    }
}

impl From<PlaceItemAuctionBid> for AnyMessage {
    fn from(m: PlaceItemAuctionBid) -> Self {
        Self::PlaceItemAuctionBid(m)
    }
}

impl From<ItemAuctionBidPosted> for AnyMessage {
    fn from(m: ItemAuctionBidPosted) -> Self {
        Self::ItemAuctionBidPosted(m)
    }
}

impl From<ItemAuctionBidResult> for AnyMessage {
    fn from(m: ItemAuctionBidResult) -> Self {
        Self::ItemAuctionBidResult(m)
    }
}

impl From<ItemAuctionExpired> for AnyMessage {
    fn from(m: ItemAuctionExpired) -> Self {
        Self::ItemAuctionExpired(m)
    }
}

impl From<ItemAuctionOutbid> for AnyMessage {
    fn from(m: ItemAuctionOutbid) -> Self {
        Self::ItemAuctionOutbid(m)
    }
}

impl From<ItemAuctionSearchResults> for AnyMessage {
    fn from(m: ItemAuctionSearchResults) -> Self {
        Self::ItemAuctionSearchResults(m)
    }
}

impl From<ItemAuctionWon> for AnyMessage {
    fn from(m: ItemAuctionWon) -> Self {
        Self::ItemAuctionWon(m)
    }
}

impl From<ItemAuctionCancelResult> for AnyMessage {
    fn from(m: ItemAuctionCancelResult) -> Self {
        Self::ItemAuctionCancelResult(m)
    }
}

impl From<MailItemDeprecationAlert> for AnyMessage {
    fn from(m: MailItemDeprecationAlert) -> Self {
        Self::MailItemDeprecationAlert(m)
    }
}

impl From<KeyBindingSetData> for AnyMessage {
    fn from(m: KeyBindingSetData) -> Self {
        Self::KeyBindingSetData(m)
    }
}

impl From<SetCurrentInputKeySet> for AnyMessage {
    fn from(m: SetCurrentInputKeySet) -> Self {
        Self::SetCurrentInputKeySet(m)
    }
}

impl From<PveLeaderboardData> for AnyMessage {
    fn from(m: PveLeaderboardData) -> Self {
        Self::PveLeaderboardData(m)
    }
}

impl From<PvpLeaderboardData> for AnyMessage {
    fn from(m: PvpLeaderboardData) -> Self {
        Self::PvpLeaderboardData(m)
    }
}

impl From<EldanForgeRequest> for AnyMessage {
    fn from(m: EldanForgeRequest) -> Self {
        Self::EldanForgeRequest(m)
    }
}

impl From<MatchingRatedPvpState> for AnyMessage {
    fn from(m: MatchingRatedPvpState) -> Self {
        Self::MatchingRatedPvpState(m)
    }
}

impl From<MatchingEligibilityUpdate> for AnyMessage {
    fn from(m: MatchingEligibilityUpdate) -> Self {
        Self::MatchingEligibilityUpdate(m)
    }
}

impl From<MatchVoteKickInitiate> for AnyMessage {
    fn from(m: MatchVoteKickInitiate) -> Self {
        Self::MatchVoteKickInitiate(m)
    }
}

impl From<MatchVoteSurrenderInitiate> for AnyMessage {
    fn from(m: MatchVoteSurrenderInitiate) -> Self {
        Self::MatchVoteSurrenderInitiate(m)
    }
}

impl From<MatchingPenaltyUpdate> for AnyMessage {
    fn from(m: MatchingPenaltyUpdate) -> Self {
        Self::MatchingPenaltyUpdate(m)
    }
}

impl From<PvpDeathmatchPoolUpdate> for AnyMessage {
    fn from(m: PvpDeathmatchPoolUpdate) -> Self {
        Self::PvpDeathmatchPoolUpdate(m)
    }
}

impl From<MatchingPvpInactivityAlert> for AnyMessage {
    fn from(m: MatchingPvpInactivityAlert) -> Self {
        Self::MatchingPvpInactivityAlert(m)
    }
}

impl From<PvpKillNotification> for AnyMessage {
    fn from(m: PvpKillNotification) -> Self {
        Self::PvpKillNotification(m)
    }
}

impl From<PvpMatchStateInit> for AnyMessage {
    fn from(m: PvpMatchStateInit) -> Self {
        Self::PvpMatchStateInit(m)
    }
}

impl From<PvpMatchFinished> for AnyMessage {
    fn from(m: PvpMatchFinished) -> Self {
        Self::PvpMatchFinished(m)
    }
}

impl From<PvpMatchStateUpdate> for AnyMessage {
    fn from(m: PvpMatchStateUpdate) -> Self {
        Self::PvpMatchStateUpdate(m)
    }
}

impl From<PvpRatingUpdate> for AnyMessage {
    fn from(m: PvpRatingUpdate) -> Self {
        Self::PvpRatingUpdate(m)
    }
}

impl From<PvpMatchTeamInfo> for AnyMessage {
    fn from(m: PvpMatchTeamInfo) -> Self {
        Self::PvpMatchTeamInfo(m)
    }
}

impl From<MatchRoleCheckMemberNotice> for AnyMessage {
    fn from(m: MatchRoleCheckMemberNotice) -> Self {
        Self::MatchRoleCheckMemberNotice(m)
    }
}

impl From<MatchQueueDebugDump> for AnyMessage {
    fn from(m: MatchQueueDebugDump) -> Self {
        Self::MatchQueueDebugDump(m)
    }
}

impl From<MatchVoteKickCanceled> for AnyMessage {
    fn from(m: MatchVoteKickCanceled) -> Self {
        Self::MatchVoteKickCanceled(m)
    }
}

impl From<MatchVoteKickFailed> for AnyMessage {
    fn from(m: MatchVoteKickFailed) -> Self {
        Self::MatchVoteKickFailed(m)
    }
}

impl From<MatchVoteKickBegin> for AnyMessage {
    fn from(m: MatchVoteKickBegin) -> Self {
        Self::MatchVoteKickBegin(m)
    }
}

impl From<MatchVoteKickResult> for AnyMessage {
    fn from(m: MatchVoteKickResult) -> Self {
        Self::MatchVoteKickResult(m)
    }
}

impl From<MatchCastVoteKick> for AnyMessage {
    fn from(m: MatchCastVoteKick) -> Self {
        Self::MatchCastVoteKick(m)
    }
}

impl From<MatchVoteKickSucceeded> for AnyMessage {
    fn from(m: MatchVoteKickSucceeded) -> Self {
        Self::MatchVoteKickSucceeded(m)
    }
}

impl From<MatchVoteSurrenderEnd> for AnyMessage {
    fn from(m: MatchVoteSurrenderEnd) -> Self {
        Self::MatchVoteSurrenderEnd(m)
    }
}

impl From<MatchVoteSurrenderBegin> for AnyMessage {
    fn from(m: MatchVoteSurrenderBegin) -> Self {
        Self::MatchVoteSurrenderBegin(m)
    }
}

impl From<MatchVoteSurrenderResult> for AnyMessage {
    fn from(m: MatchVoteSurrenderResult) -> Self {
        Self::MatchVoteSurrenderResult(m)
    }
}

impl From<MatchCastVoteSurrender> for AnyMessage {
    fn from(m: MatchCastVoteSurrender) -> Self {
        Self::MatchCastVoteSurrender(m)
    }
}

impl From<MatchingAverageWaitTimeUpdate> for AnyMessage {
    fn from(m: MatchingAverageWaitTimeUpdate) -> Self {
        Self::MatchingAverageWaitTimeUpdate(m)
    }
}

impl From<OwnedCommodityOrders> for AnyMessage {
    fn from(m: OwnedCommodityOrders) -> Self {
        Self::OwnedCommodityOrders(m)
    }
}

impl From<OwnedItemAuctions> for AnyMessage {
    fn from(m: OwnedItemAuctions) -> Self {
        Self::OwnedItemAuctions(m)
    }
}

impl From<PetCustomizationFailed> for AnyMessage {
    fn from(m: PetCustomizationFailed) -> Self {
        Self::PetCustomizationFailed(m)
    }
}

impl From<ReportPlayerSpamOrAbuse> for AnyMessage {
    fn from(m: ReportPlayerSpamOrAbuse) -> Self {
        Self::ReportPlayerSpamOrAbuse(m)
    }
}

impl From<SubmitSupportTicket> for AnyMessage {
    fn from(m: SubmitSupportTicket) -> Self {
        Self::SubmitSupportTicket(m)
    }
}

impl From<PostCommodityOrder> for AnyMessage {
    fn from(m: PostCommodityOrder) -> Self {
        Self::PostCommodityOrder(m)
    }
}

impl From<PostCommodityOrderResult> for AnyMessage {
    fn from(m: PostCommodityOrderResult) -> Self {
        Self::PostCommodityOrderResult(m)
    }
}

impl From<PostItemAuction> for AnyMessage {
    fn from(m: PostItemAuction) -> Self {
        Self::PostItemAuction(m)
    }
}

impl From<PostItemAuctionResult> for AnyMessage {
    fn from(m: PostItemAuctionResult) -> Self {
        Self::PostItemAuctionResult(m)
    }
}

impl From<PrimalMatrixStateUpdate> for AnyMessage {
    fn from(m: PrimalMatrixStateUpdate) -> Self {
        Self::PrimalMatrixStateUpdate(m)
    }
}

impl From<InitiatePTRCharacterCopyInWorld> for AnyMessage {
    fn from(m: InitiatePTRCharacterCopyInWorld) -> Self {
        Self::InitiatePTRCharacterCopyInWorld(m)
    }
}

impl From<PublicEventBombDropped> for AnyMessage {
    fn from(m: PublicEventBombDropped) -> Self {
        Self::PublicEventBombDropped(m)
    }
}

impl From<PublicEventBombStatus> for AnyMessage {
    fn from(m: PublicEventBombStatus) -> Self {
        Self::PublicEventBombStatus(m)
    }
}

impl From<PublicEventObjectiveStartNotify> for AnyMessage {
    fn from(m: PublicEventObjectiveStartNotify) -> Self {
        Self::PublicEventObjectiveStartNotify(m)
    }
}

impl From<PublicEventRequestScoreboard> for AnyMessage {
    fn from(m: PublicEventRequestScoreboard) -> Self {
        Self::PublicEventRequestScoreboard(m)
    }
}

impl From<ActivePublicEventState> for AnyMessage {
    fn from(m: ActivePublicEventState) -> Self {
        Self::ActivePublicEventState(m)
    }
}

impl From<RaidInfoRequest> for AnyMessage {
    fn from(m: RaidInfoRequest) -> Self {
        Self::RaidInfoRequest(m)
    }
}

impl From<RaidInfoResponse> for AnyMessage {
    fn from(m: RaidInfoResponse) -> Self {
        Self::RaidInfoResponse(m)
    }
}

impl From<GenericMapNodeState> for AnyMessage {
    fn from(m: GenericMapNodeState) -> Self {
        Self::GenericMapNodeState(m)
    }
}

impl From<GenericMapNodeSelect> for AnyMessage {
    fn from(m: GenericMapNodeSelect) -> Self {
        Self::GenericMapNodeSelect(m)
    }
}

impl From<GenericMapShow> for AnyMessage {
    fn from(m: GenericMapShow) -> Self {
        Self::GenericMapShow(m)
    }
}

impl From<StoryPanelDialogHide> for AnyMessage {
    fn from(m: StoryPanelDialogHide) -> Self {
        Self::StoryPanelDialogHide(m)
    }
}

impl From<RealmFirstAchievementAnnounce> for AnyMessage {
    fn from(m: RealmFirstAchievementAnnounce) -> Self {
        Self::RealmFirstAchievementAnnounce(m)
    }
}

impl From<RealmMessages> for AnyMessage {
    fn from(m: RealmMessages) -> Self {
        Self::RealmMessages(m)
    }
}

impl From<RedeemCREDD> for AnyMessage {
    fn from(m: RedeemCREDD) -> Self {
        Self::RedeemCREDD(m)
    }
}

impl From<VisualEffectsEnd> for AnyMessage {
    fn from(m: VisualEffectsEnd) -> Self {
        Self::VisualEffectsEnd(m)
    }
}

impl From<VisualEffectEnd> for AnyMessage {
    fn from(m: VisualEffectEnd) -> Self {
        Self::VisualEffectEnd(m)
    }
}

impl From<UnitVisualEffectsEnd> for AnyMessage {
    fn from(m: UnitVisualEffectsEnd) -> Self {
        Self::UnitVisualEffectsEnd(m)
    }
}

impl From<RenameCommunity> for AnyMessage {
    fn from(m: RenameCommunity) -> Self {
        Self::RenameCommunity(m)
    }
}

impl From<PvpLeaderboardRequest> for AnyMessage {
    fn from(m: PvpLeaderboardRequest) -> Self {
        Self::PvpLeaderboardRequest(m)
    }
}

impl From<PveLeaderboardRequest> for AnyMessage {
    fn from(m: PveLeaderboardRequest) -> Self {
        Self::PveLeaderboardRequest(m)
    }
}

impl From<PlayerLevelUpBroadcastRequest> for AnyMessage {
    fn from(m: PlayerLevelUpBroadcastRequest) -> Self {
        Self::PlayerLevelUpBroadcastRequest(m)
    }
}

impl From<ReturnPendingGift> for AnyMessage {
    fn from(m: ReturnPendingGift) -> Self {
        Self::ReturnPendingGift(m)
    }
}

impl From<RewardRotationGrantRemove> for AnyMessage {
    fn from(m: RewardRotationGrantRemove) -> Self {
        Self::RewardRotationGrantRemove(m)
    }
}

impl From<RewardRotationGrantsSnapshot> for AnyMessage {
    fn from(m: RewardRotationGrantsSnapshot) -> Self {
        Self::RewardRotationGrantsSnapshot(m)
    }
}

impl From<RewardRotationGrantUpdate> for AnyMessage {
    fn from(m: RewardRotationGrantUpdate) -> Self {
        Self::RewardRotationGrantUpdate(m)
    }
}

impl From<RewardRotationsUpdate> for AnyMessage {
    fn from(m: RewardRotationsUpdate) -> Self {
        Self::RewardRotationsUpdate(m)
    }
}

impl From<RewardRotationGrantAdd> for AnyMessage {
    fn from(m: RewardRotationGrantAdd) -> Self {
        Self::RewardRotationGrantAdd(m)
    }
}

impl From<RequestRewardRotationUpdate> for AnyMessage {
    fn from(m: RequestRewardRotationUpdate) -> Self {
        Self::RequestRewardRotationUpdate(m)
    }
}

impl From<RequestItemAuctions> for AnyMessage {
    fn from(m: RequestItemAuctions) -> Self {
        Self::RequestItemAuctions(m)
    }
}

impl From<DestinationArrowUpdate> for AnyMessage {
    fn from(m: DestinationArrowUpdate) -> Self {
        Self::DestinationArrowUpdate(m)
    }
}

impl From<SpellInteractionResult> for AnyMessage {
    fn from(m: SpellInteractionResult) -> Self {
        Self::SpellInteractionResult(m)
    }
}

impl From<SplineCreate> for AnyMessage {
    fn from(m: SplineCreate) -> Self {
        Self::SplineCreate(m)
    }
}

impl From<SplineCloneOffset> for AnyMessage {
    fn from(m: SplineCloneOffset) -> Self {
        Self::SplineCloneOffset(m)
    }
}

impl From<SplineDestroy> for AnyMessage {
    fn from(m: SplineDestroy) -> Self {
        Self::SplineDestroy(m)
    }
}

impl From<SplineKeepAliveQuery> for AnyMessage {
    fn from(m: SplineKeepAliveQuery) -> Self {
        Self::SplineKeepAliveQuery(m)
    }
}

impl From<SteamAuthSessionTicket> for AnyMessage {
    fn from(m: SteamAuthSessionTicket) -> Self {
        Self::SteamAuthSessionTicket(m)
    }
}

impl From<StorefrontCompleteOrderVirtualCurrencyPackage> for AnyMessage {
    fn from(m: StorefrontCompleteOrderVirtualCurrencyPackage) -> Self {
        Self::StorefrontCompleteOrderVirtualCurrencyPackage(m)
    }
}

impl From<StorefrontPurchaseVirtualCurrencyPackage> for AnyMessage {
    fn from(m: StorefrontPurchaseVirtualCurrencyPackage) -> Self {
        Self::StorefrontPurchaseVirtualCurrencyPackage(m)
    }
}

impl From<SummonVanityPet> for AnyMessage {
    fn from(m: SummonVanityPet) -> Self {
        Self::SummonVanityPet(m)
    }
}

impl From<SubmitSuggestion> for AnyMessage {
    fn from(m: SubmitSuggestion) -> Self {
        Self::SubmitSuggestion(m)
    }
}

impl From<WorldSessionResetTrigger> for AnyMessage {
    fn from(m: WorldSessionResetTrigger) -> Self {
        Self::WorldSessionResetTrigger(m)
    }
}

impl From<MapTrackedUnitDisable> for AnyMessage {
    fn from(m: MapTrackedUnitDisable) -> Self {
        Self::MapTrackedUnitDisable(m)
    }
}

impl From<MapTrackedUnitUpdate> for AnyMessage {
    fn from(m: MapTrackedUnitUpdate) -> Self {
        Self::MapTrackedUnitUpdate(m)
    }
}

impl From<UnitTetherAnchor> for AnyMessage {
    fn from(m: UnitTetherAnchor) -> Self {
        Self::UnitTetherAnchor(m)
    }
}

impl From<PlayerModifierRemove> for AnyMessage {
    fn from(m: PlayerModifierRemove) -> Self {
        Self::PlayerModifierRemove(m)
    }
}

impl From<UnitMiniMapMarkerChanged> for AnyMessage {
    fn from(m: UnitMiniMapMarkerChanged) -> Self {
        Self::UnitMiniMapMarkerChanged(m)
    }
}

impl From<LootItemLootable> for AnyMessage {
    fn from(m: LootItemLootable) -> Self {
        Self::LootItemLootable(m)
    }
}

impl From<UnitVisibility> for AnyMessage {
    fn from(m: UnitVisibility) -> Self {
        Self::UnitVisibility(m)
    }
}

impl From<PublicEventUnitSnapshot> for AnyMessage {
    fn from(m: PublicEventUnitSnapshot) -> Self {
        Self::PublicEventUnitSnapshot(m)
    }
}

impl From<PublicEventUnitDelta> for AnyMessage {
    fn from(m: PublicEventUnitDelta) -> Self {
        Self::PublicEventUnitDelta(m)
    }
}

impl From<UnitPvpFlagsUpdate> for AnyMessage {
    fn from(m: UnitPvpFlagsUpdate) -> Self {
        Self::UnitPvpFlagsUpdate(m)
    }
}

impl From<UnitLinkTargetUpdate> for AnyMessage {
    fn from(m: UnitLinkTargetUpdate) -> Self {
        Self::UnitLinkTargetUpdate(m)
    }
}

impl From<PlayerModifierSet> for AnyMessage {
    fn from(m: PlayerModifierSet) -> Self {
        Self::PlayerModifierSet(m)
    }
}

impl From<CharacterEntitlementUpdate> for AnyMessage {
    fn from(m: CharacterEntitlementUpdate) -> Self {
        Self::CharacterEntitlementUpdate(m)
    }
}

impl From<UnitExperienceGainList> for AnyMessage {
    fn from(m: UnitExperienceGainList) -> Self {
        Self::UnitExperienceGainList(m)
    }
}

impl From<UnitIdListUpdate> for AnyMessage {
    fn from(m: UnitIdListUpdate) -> Self {
        Self::UnitIdListUpdate(m)
    }
}

impl From<UnitGroupChanged> for AnyMessage {
    fn from(m: UnitGroupChanged) -> Self {
        Self::UnitGroupChanged(m)
    }
}

impl From<UnitAuxiliaryValueUpdate> for AnyMessage {
    fn from(m: UnitAuxiliaryValueUpdate) -> Self {
        Self::UnitAuxiliaryValueUpdate(m)
    }
}

impl From<UnitTaggerUpdate> for AnyMessage {
    fn from(m: UnitTaggerUpdate) -> Self {
        Self::UnitTaggerUpdate(m)
    }
}

impl From<UnitHealthCeiling> for AnyMessage {
    fn from(m: UnitHealthCeiling) -> Self {
        Self::UnitHealthCeiling(m)
    }
}

impl From<UnitHealthFloor> for AnyMessage {
    fn from(m: UnitHealthFloor) -> Self {
        Self::UnitHealthFloor(m)
    }
}

impl From<SpellCastWithServiceToken> for AnyMessage {
    fn from(m: SpellCastWithServiceToken) -> Self {
        Self::SpellCastWithServiceToken(m)
    }
}

impl From<WarPartyBossTokensUpdate> for AnyMessage {
    fn from(m: WarPartyBossTokensUpdate) -> Self {
        Self::WarPartyBossTokensUpdate(m)
    }
}

impl From<WarPartyMatchResults> for AnyMessage {
    fn from(m: WarPartyMatchResults) -> Self {
        Self::WarPartyMatchResults(m)
    }
}

impl From<WarPartyListBossTokensRequest> for AnyMessage {
    fn from(m: WarPartyListBossTokensRequest) -> Self {
        Self::WarPartyListBossTokensRequest(m)
    }
}

impl From<WarplotBattleStateUpdate> for AnyMessage {
    fn from(m: WarplotBattleStateUpdate) -> Self {
        Self::WarplotBattleStateUpdate(m)
    }
}

impl From<WhoRequest> for AnyMessage {
    fn from(m: WhoRequest) -> Self {
        Self::WhoRequest(m)
    }
}

impl From<WhoResponse> for AnyMessage {
    fn from(m: WhoResponse) -> Self {
        Self::WhoResponse(m)
    }
}

impl From<ZoneMapUpdateHexGroup> for AnyMessage {
    fn from(m: ZoneMapUpdateHexGroup) -> Self {
        Self::ZoneMapUpdateHexGroup(m)
    }
}

impl From<AccountEntitlements> for AnyMessage {
    fn from(m: AccountEntitlements) -> Self {
        Self::AccountEntitlements(m)
    }
}

impl From<AccountItemCooldowns> for AnyMessage {
    fn from(m: AccountItemCooldowns) -> Self {
        Self::AccountItemCooldowns(m)
    }
}

impl From<AccountWeeklyOmnibits> for AnyMessage {
    fn from(m: AccountWeeklyOmnibits) -> Self {
        Self::AccountWeeklyOmnibits(m)
    }
}

impl From<AccountPrivilegeRestrictionUpdate> for AnyMessage {
    fn from(m: AccountPrivilegeRestrictionUpdate) -> Self {
        Self::AccountPrivilegeRestrictionUpdate(m)
    }
}

impl From<AccountSupportTicketResult> for AnyMessage {
    fn from(m: AccountSupportTicketResult) -> Self {
        Self::AccountSupportTicketResult(m)
    }
}

impl From<AccountItemCooldownUpdate> for AnyMessage {
    fn from(m: AccountItemCooldownUpdate) -> Self {
        Self::AccountItemCooldownUpdate(m)
    }
}

impl From<AccountPendingItemRemove> for AnyMessage {
    fn from(m: AccountPendingItemRemove) -> Self {
        Self::AccountPendingItemRemove(m)
    }
}

impl From<AccountWalletUpdate> for AnyMessage {
    fn from(m: AccountWalletUpdate) -> Self {
        Self::AccountWalletUpdate(m)
    }
}

impl From<CharacterGenericUnlockList> for AnyMessage {
    fn from(m: CharacterGenericUnlockList) -> Self {
        Self::CharacterGenericUnlockList(m)
    }
}

impl From<CharacterGenericUnlockAdded> for AnyMessage {
    fn from(m: CharacterGenericUnlockAdded) -> Self {
        Self::CharacterGenericUnlockAdded(m)
    }
}

impl From<AccountGenericUnlockAdded> for AnyMessage {
    fn from(m: AccountGenericUnlockAdded) -> Self {
        Self::AccountGenericUnlockAdded(m)
    }
}

impl From<AccountGenericUnlockSnapshot> for AnyMessage {
    fn from(m: AccountGenericUnlockSnapshot) -> Self {
        Self::AccountGenericUnlockSnapshot(m)
    }
}

impl From<GenericUnlockResult> for AnyMessage {
    fn from(m: GenericUnlockResult) -> Self {
        Self::GenericUnlockResult(m)
    }
}

impl From<StoreError> for AnyMessage {
    fn from(m: StoreError) -> Self {
        Self::StoreError(m)
    }
}

impl From<StoreCompleteOrderVirtualCurrencyPackageResult> for AnyMessage {
    fn from(m: StoreCompleteOrderVirtualCurrencyPackageResult) -> Self {
        Self::StoreCompleteOrderVirtualCurrencyPackageResult(m)
    }
}

impl From<StorePurchaseVirtualCurrencyPackageResult> for AnyMessage {
    fn from(m: StorePurchaseVirtualCurrencyPackageResult) -> Self {
        Self::StorePurchaseVirtualCurrencyPackageResult(m)
    }
}
