# Server opcodes to implement

> Generated from the **bezgelor** server source (github.com/jrimmer/bezgelor, the
> kirmm.in WildStar emulator). These are the **client → server** opcodes the server
> has handlers for — i.e. every message the server *expects* a client to send.
> Openstar is the client, so each unchecked box is a client feature that must
> eventually build and send this packet (and parse the matching server reply).
>
> Opcode values are canonical NexusForever `GameMessageOpcode` ids (plus bezgelor's
> `@extra` additions). Source of truth: `apps/bezgelor_protocol/.../packet_registry.ex`
> (protocol-layer defaults) + `apps/bezgelor_world/.../handler_registration.ex`
> (world-layer, registered at runtime) + `.../opcode/table.ex`.

**Coverage:** 8 implemented, 2 partial, 272 to do (of 282 handled client opcodes).

Legend: `[x]` implemented in Openstar · `[~]` partial · `[ ]` not started.

---

## Session & handshake  (4/14 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [~] | `0x0000` | State | `Handler.StateHandler` |
| [ ] | `0x00BF` | ClientLogoutRequest | `Handler.LogoutHandler` |
| [ ] | `0x00C0` | ClientLogoutConfirm | `Handler.LogoutConfirmHandler` |
| [x] | `0x00F2` | ClientEnteredWorld | `Handler.WorldEntryHandler` |
| [ ] | `0x0241` | ClientPregameKeepAlive | `Handler.KeepAliveHandler` |
| [x] | `0x0244` | ClientEncrypted | `Handler.EncryptedHandler` |
| [ ] | `0x025C` | ClientPacked | `Handler.PackedHandler` |
| [ ] | `0x038C` | ClientPackedWorld | `Handler.PackedWorldHandler` |
| [x] | `0x058F` | ClientHelloRealm | `Handler.WorldAuthHandler` |
| [x] | `0x0592` | ClientHelloAuth | `Handler.RealmAuthHandler` |
| [ ] | `0x0597` | ClientPlayerInfoRequest | `PlayerInfoHandler` |
| [ ] | `0x0693` | ClientPlayedRequest | `Handler.PlayedHandler` |
| [ ] | `0x07A4` | ClientRealmList | `Handler.RealmListHandler` |
| [ ] | `0x07DF` | ClientRealmSelect | `Handler.RealmSelectHandler` |

## Character management  (2/5 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x0144` | ClientCharacterAppearanceChange | `StylistHandler` |
| [ ] | `0x025B` | ClientCharacterCreate | `Handler.CharacterCreateHandler` |
| [ ] | `0x0352` | ClientCharacterDelete | `Handler.CharacterDeleteHandler` |
| [x] | `0x07DD` | ClientCharacterSelect | `Handler.CharacterSelectHandler` |
| [x] | `0x07E0` | ClientCharacterList | `Handler.CharacterListHandler` |

## Movement, entity & world state  (2/12 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x00DE` | ClientDash | `Handler.DashHandler` |
| [ ] | `0x014E` | ClientEntityInteractChair | `BezgelorWorld.Handler.ChairHandler` |
| [ ] | `0x015C` | ClientCCStateKnockdownBreak | `Handler.KnockdownBreakHandler` |
| [ ] | `0x017E` | ClientSetSprintState | `Handler.SprintStateHandler` |
| [ ] | `0x0185` | ClientEntitySelect | `Handler.EntitySelectHandler` |
| [ ] | `0x0356` | ClientDialogOpened | `Handler.DialogOpenedHandler` |
| [x] | `0x0635` | Server0635 | `Handler.MovementControlAckHandler` |
| [x] | `0x0637` | ClientEntityCommand | `Handler.EntityCommandHandler` |
| [ ] | `0x063A` | ClientZoneChange | `Handler.ZoneChangeHandler` |
| [ ] | `0x063B` | ClientPlayerMovementSpeedUpdate | `Handler.MovementSpeedUpdateHandler` |
| [ ] | `0x0720` | ClientCinematicState | `CinematicHandler` |
| [ ] | `0x07EA` | ClientEntityInteract | `NpcHandler` |

## Spells & combat  (0/20 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x0097` | ClientActivateUnitCast | `Handler.ActivateUnitCastHandler` |
| [ ] | `0x0098` | ClientCastBindPointSpell | `BindHandler` |
| [ ] | `0x0099` | ClientCastPathExplorerSearching | `PathMissionHandler.Searching` |
| [ ] | `0x009A` | ClientCastSpell | `Handler.CastSpellHandler` |
| [ ] | `0x009B` | ClientMoveToCast | `Handler.MoveToCastHandler` |
| [ ] | `0x009D` | ClientCastObjectiveAbility | `QuestHandler.CastObjectiveAbility` |
| [ ] | `0x00B3` | ClientActivateUnit | `Handler.ActivateUnitHandler` |
| [ ] | `0x00D5` | ClientCombatOptions | `Handler.OptionsHandler.CombatOptions` |
| [ ] | `0x00E3` | ClientCastDefaultAttack | `Handler.DefaultAttackHandler` |
| [ ] | `0x00E4` | ClientResurrectRequest | `Handler.ResurrectRequestHandler` |
| [ ] | `0x015A` | ClientResurrectAccept | `Handler.ResurrectAcceptHandler` |
| [ ] | `0x0248` | ClientCombatLogDisableOthers | `Handler.OptionsHandler.CombatLogDisableOthers` |
| [ ] | `0x0249` | ClientCombatLogDisables | `Handler.OptionsHandler.CombatLogDisables` |
| [ ] | `0x04DB` | ClientCastSpellContinuous | `Handler.CastSpellContinuousHandler` |
| [ ] | `0x0617` | ClientMatchingMatchCastVoteKick | `BezgelorWorld.Handler.MatchingHandler.CastVoteKick` |
| [ ] | `0x0624` | ClientMatchingMatchCastVoteSurrender | `BezgelorWorld.Handler.MatchingHandler.CastVoteDisband` |
| [ ] | `0x071B` | ClientRandomRollRequest | `Handler.RandomRollHandler` |
| [ ] | `0x0801` | ClientSpellStopCast | `Handler.SpellStopCastHandler` |
| [ ] | `0x0802` | ClientCancelEffect | `Handler.CancelEffectHandler` |
| [ ] | `0x0805` | ClientSpellClientSideInteraction | `Handler.SpellClientSideInteractionHandler` |

## Specs, AMPs & action sets  (0/6 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x00B1` | ClientRequestActionSetChanges | `SpecHandler.Changes` |
| [ ] | `0x0151` | ClientRespecAmps | `SpecHandler.Respec` |
| [ ] | `0x016A` | ClientNonSpellActionSetChanges | `SpecHandler.NonSpell` |
| [ ] | `0x016F` | ClientSetStance | `SpecHandler.SetStance` |
| [ ] | `0x0174` | ClientSetSpec | `SpecHandler.SetSpec` |
| [ ] | `0x01A2` | ClientCommitAmpSpec | `SpecHandler.CommitAmps` |

## Items & inventory  (0/10 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x00B6` | ClientItemBankOperation | `BezgelorWorld.Handler.ItemBankOperationHandler` |
| [ ] | `0x012A` | ClientItemMoveToSupplySatchel | `MoveToSatchel` |
| [ ] | `0x0149` | ClientItemDelete | `ItemDeleteHandler` |
| [ ] | `0x014C` | ClientRepairItems | `RepairHandler` |
| [ ] | `0x015E` | ClientItemUseLootBag | `UseLootBag` |
| [ ] | `0x017D` | ClientItemSplit | `ItemSplitHandler` |
| [ ] | `0x0182` | ClientItemMove | `ItemMoveHandler` |
| [ ] | `0x0184` | ClientItemMoveFromSupplySatchel | `MoveFromSatchel` |
| [ ] | `0x0400` | ClientItemGenericUnlock | `AccountHandler.GenericUnlock` |
| [ ] | `0x0943` | ClientItemUse | `BezgelorWorld.Handler.ItemUseHandler` |

## Vendors  (0/5 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x00BB` | ClientBuybackItemFromVendor | `VendorBuybackHandler` |
| [ ] | `0x00BE` | ClientVendorPurchase | `VendorPurchaseHandler` |
| [ ] | `0x0166` | ClientSellItemToVendor | `VendorSellHandler` |
| [ ] | `0x0167` | ClientSellJunkToVendor | `VendorSellJunkHandler` |
| [ ] | `0x0525` | ClientHousingVendorList | `BezgelorWorld.Handler.HousingHandler.VendorList` |

## Loot  (0/4 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x00B5` | ClientLootAssignMaster | `LootHandler.AssignMaster` |
| [ ] | `0x014F` | ClientLootItem | `LootHandler.LootItem` |
| [ ] | `0x015D` | ClientLootRollAction | `LootHandler.RollAction` |
| [ ] | `0x01AD` | ClientLootVacuum | `LootHandler.Vacuum` |

## Mail  (0/8 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x011E` | ClientMailDelete | `MailHandler.Delete` |
| [ ] | `0x0122` | ClientMailOpen | `MailHandler.Open` |
| [ ] | `0x0123` | ClientMailPayCod | `MailHandler.PayCod` |
| [ ] | `0x0124` | ClientMailReturn | `MailHandler.Return` |
| [ ] | `0x0125` | ClientMailTakeAllFromSelection | `MailHandler.TakeAll` |
| [ ] | `0x0126` | ClientMailTakeAttachment | `MailHandler.TakeAttachment` |
| [ ] | `0x0127` | ClientMailTakeCash | `MailHandler.TakeCash` |
| [ ] | `0x0168` | ClientMailSend | `MailHandler.Send` |

## Quests & dialog  (0/9 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x035A` | ClientQuestAbandon | `QuestHandler.Abandon` |
| [ ] | `0x035B` | ClientQuestAccept | `QuestHandler.Accept` |
| [ ] | `0x035D` | ClientQuestComplete | `QuestHandler.Complete` |
| [ ] | `0x035E` | ClientQuestSetIgnore | `QuestHandler.SetIgnore` |
| [ ] | `0x0360` | ClientCommunicatorAction | `QuestHandler.CommunicatorAction` |
| [ ] | `0x0364` | ClientQuestSetTracked | `QuestHandler.SetTracked` |
| [ ] | `0x0365` | ClientQuestRetry | `QuestHandler.Retry` |
| [ ] | `0x045E` | ClientQuestShareResult | `QuestHandler.ShareResult` |
| [ ] | `0x045F` | ClientQuestShare | `QuestHandler.Share` |

## Paths (Explorer/Scientist/Settler/Soldier)  (0/10 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x00F0` | ClientPathScientistDismissScanbot | `PathMissionHandler.DismissScanbot` |
| [ ] | `0x00F3` | ClientPathExplorerProgressReport | `PathMissionHandler.ProgressReport` |
| [ ] | `0x00F9` | ClientPathExplorerPowerMapProgress | `PathMissionHandler.PowerMapProgress` |
| [ ] | `0x015F` | ClientPathScientistDismissScanbotPathAction | `PathMissionHandler.DismissScanbotPathAction` |
| [ ] | `0x0180` | ClientPathScientistRequestScanbot | `PathMissionHandler.RequestScanbot` |
| [ ] | `0x066A` | ClientPathMissionAttemptScientistExperimentation | `PathMissionHandler.AttemptExperimentation` |
| [ ] | `0x0670` | ClientPathSettlerImprovementBuildTier | `PathMissionHandler.BuildTier` |
| [ ] | `0x068C` | ClientPathScientistSetScannerName | `PetHandler.Rename` |
| [ ] | `0x06B2` | ClientPathChangeRequest | `Handler.PathRequestHandler.Change` |
| [ ] | `0x06BD` | ClientPathUnlockRequest | `Handler.PathRequestHandler.Unlock` |

## Pets & vanity pets  (0/5 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x0073` | ClientPetBarCommand | `PetHandler.BarCommand` |
| [ ] | `0x068A` | ClientPetCommand | `PetHandler.Command` |
| [ ] | `0x068E` | ClientPetSetStance | `PetHandler.Stance` |
| [ ] | `0x07ED` | ClientPetCustomisation | `PetHandler.Customisation` |
| [ ] | `0x082F` | ClientSummonVanityPet | `PetHandler.Summon` |

## Costumes  (0/4 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x0255` | ClientCostumeSave | `CostumeHandler.Save` |
| [ ] | `0x0256` | ClientCostumeSet | `CostumeHandler.Set` |
| [ ] | `0x038B` | ClientCostumeItemForget | `CostumeHandler.Forget` |
| [ ] | `0x090F` | ClientCostumeItemUnlock | `CostumeHandler.Unlock` |

## Chat & social  (0/16 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x01BA` | ClientChatJoin | `SocialHandler.Join` |
| [ ] | `0x01BD` | ClientChatKick | `SocialHandler.Kick` |
| [ ] | `0x01BE` | ClientChatLeave | `SocialHandler.Leave` |
| [~] | `0x01C3` | ClientChat | `ClientChatHandler` |
| [ ] | `0x01CD` | ClientChatModerator | `SocialHandler.Moderator` |
| [ ] | `0x01CE` | ClientChatMute | `SocialHandler.Mute` |
| [ ] | `0x01CF` | ClientChatOwner | `SocialHandler.Owner` |
| [ ] | `0x01D0` | ClientChatPassword | `SocialHandler.Password` |
| [ ] | `0x01D2` | ClientChatList | `SocialHandler.List` |
| [ ] | `0x01D4` | ClientChatWhisper | `SocialHandler.Whisper` |
| [ ] | `0x037E` | ClientEmote | `Handler.EmoteHandler` |
| [ ] | `0x0546` | ClientICCommChannelJoin | `BezgelorWorld.Handler.FieldKitHandler.Join` |
| [ ] | `0x0549` | ClientICCommChannelNotJoined | `BezgelorWorld.Handler.FieldKitHandler.NotJoined` |
| [ ] | `0x054B` | ClientICCommMessage | `BezgelorWorld.Handler.FieldKitHandler.Message` |
| [ ] | `0x0552` | ClientInspectPlayerRequest | `BezgelorWorld.Handler.InspectHandler` |
| [ ] | `0x0959` | ClientWhoRequest | `SocialHandler.WhoRequest` |

## Friends  (0/21 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x00B8` | ClientFriendshipBlock | `SocialHandler.Block` |
| [ ] | `0x0397` | ClientFriendshipAccountAddByEmail | `SocialHandler.AccountAddByEmail` |
| [ ] | `0x0398` | ClientFriendshipAccountUpgradeFromFriend | `SocialHandler.AccountUpgrade` |
| [ ] | `0x039B` | ClientFriendshipAccountSetPublicDisplayName | `SocialHandler.AccountSetDisplayName` |
| [ ] | `0x039D` | ClientFriendshipAccountSetPrivateData | `SocialHandler.AccountSetPrivateData` |
| [ ] | `0x039E` | ClientFriendshipIgnoreStrangersState | `SocialHandler.IgnoreStrangers` |
| [ ] | `0x03A1` | ClientFriendshipAccountInviteResponse | `SocialHandler.AccountInviteResponse` |
| [ ] | `0x03A2` | ClientFriendshipAccountInviteMarkSeen | `SocialHandler.AccountInviteMarkSeen` |
| [ ] | `0x03A7` | ClientFriendshipAccountPersonalPresenceChange | `SocialHandler.PresenceChange` |
| [ ] | `0x03AC` | ClientFriendshipAccountSetPublicNote | `SocialHandler.AccountSetPublicNote` |
| [ ] | `0x03AF` | ClientFriendshipAccountRemove | `SocialHandler.AccountRemove` |
| [ ] | `0x03B3` | ClientFriendshipAccountAddByIdentity | `SocialHandler.AddByIdentity` |
| [ ] | `0x03B4` | ClientFriendshipAddByName | `SocialHandler.AddByName` |
| [ ] | `0x03B7` | ClientFriendshipSetAutoResponseMessage | `SocialHandler.SetAutoResponse` |
| [ ] | `0x03BC` | ClientFriendshipInviteResponse | `SocialHandler.InviteResponse` |
| [ ] | `0x03BD` | ClientFriendshipInviteMarkSeen | `SocialHandler.InviteMarkSeen` |
| [ ] | `0x03BF` | ClientFriendshipGetLocations | `SocialHandler.GetLocations` |
| [ ] | `0x03C1` | ClientFriendshipRemoveByIdentity | `SocialHandler.RemoveByIdentity` |
| [ ] | `0x03C2` | ClientFriendshipRemoveByName | `SocialHandler.RemoveByName` |
| [ ] | `0x03C7` | ClientFriendshipSetNoteByIdentity | `SocialHandler.SetNoteByIdentity` |
| [ ] | `0x03C8` | ClientFriendshipSetNoteByName | `SocialHandler.SetNoteByName` |

## Groups / parties  (0/12 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x0406` | ClientGroupFlagsChanged | `GroupHandler.FlagsChanged` |
| [ ] | `0x0408` | ClientGroupSetRole | `GroupHandler.SetRole` |
| [ ] | `0x0416` | ClientGroupInvite | `GroupHandler.Invite` |
| [ ] | `0x041A` | ClientGroupInviteResponse | `GroupHandler.InviteResponse` |
| [ ] | `0x0422` | ClientGroupRequestJoin | `GroupHandler.RequestJoin` |
| [ ] | `0x0428` | ClientGroupKick | `GroupHandler.Kick` |
| [ ] | `0x042B` | ClientGroupLeave | `GroupHandler.Leave` |
| [ ] | `0x042E` | ClientGroupLootRulesChange | `GroupHandler.LootRulesChange` |
| [ ] | `0x0432` | ClientGroupMarkUnit | `GroupHandler.MarkUnit` |
| [ ] | `0x0446` | ClientGroupPromote | `GroupHandler.Promote` |
| [ ] | `0x044A` | ClientGroupSendReadyCheck | `GroupHandler.SendReadyCheck` |
| [ ] | `0x0453` | ClientGroupRequestJoinResponse | `GroupHandler.RequestJoinResponse` |

## Guilds  (0/14 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x010C` | ClientGuildHolomarkUpdate | `GuildHandler.HolomarkUpdate` |
| [ ] | `0x0471` | ClientGuildBankTransaction | `GuildHandler.BankTransaction` |
| [ ] | `0x0473` | ClientGuildBankTransaction2 | `GuildHandler.BankTransaction2` |
| [ ] | `0x0477` | ClientGuildBankTabOpen | `GuildHandler.BankTabOpen` |
| [ ] | `0x0481` | ClientGuildRegister | `GuildHandler.Register` |
| [ ] | `0x0490` | ClientGuildInviteResponse | `GuildHandler.InviteResponse` |
| [ ] | `0x04A6` | ClientGuildStandardModify | `GuildHandler.StandardModify` |
| [ ] | `0x04A8` | ClientGuildBankMoneyTransaction | `GuildHandler.BankMoney` |
| [ ] | `0x04B1` | ClientGuildOperation | `GuildHandler.Operation` |
| [ ] | `0x04B2` | ClientGuildPerkActivate | `GuildHandler.PerkActivate` |
| [ ] | `0x04B3` | ClientGuildBankTabRename | `GuildHandler.BankTabRename` |
| [ ] | `0x04CF` | ClientGuildSetStandard | `GuildHandler.SetStandard` |
| [ ] | `0x076F` | ClientRecruitmentGuildSubscribe | `GuildHandler.RecruitmentSubscribe` |
| [ ] | `0x0956` | ClientWarPartyBossTokensRequest | `GuildHandler.BossTokens` |

## Housing  (0/19 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x00C9` | ClientHousingResidencePrivacyLevel | `BezgelorWorld.Handler.HousingHandler.Privacy` |
| [ ] | `0x04E6` | ClientHousingPlaceDecor | `BezgelorWorld.Handler.HousingHandler.PlaceDecor` |
| [ ] | `0x04E7` | ClientHousingAddItemToCrate | `BezgelorWorld.Handler.HousingHandler.AddItemToCrate` |
| [ ] | `0x04EC` | ClientHousingCrateAllDecor | `BezgelorWorld.Handler.HousingHandler.CrateAll` |
| [ ] | `0x050A` | ClientHousingRemodel | `BezgelorWorld.Handler.HousingHandler.Remodel` |
| [ ] | `0x050B` | ClientHousingDecorUpdate | `BezgelorWorld.Handler.HousingHandler.DecorUpdate` |
| [ ] | `0x050D` | ClientHousingChangeInteriorWallpaper | `BezgelorWorld.Handler.HousingHandler.InteriorWallpaper` |
| [ ] | `0x050E` | ClientHousingFlagsUpdate | `BezgelorWorld.Handler.HousingHandler.FlagsUpdate` |
| [ ] | `0x0510` | ClientHousingPlugUpdate | `BezgelorWorld.Handler.HousingHandler.PlugUpdate` |
| [ ] | `0x0512` | ClientHousingNeighbourInvite | `BezgelorWorld.Handler.HousingHandler.NeighbourInvite` |
| [ ] | `0x0513` | ClientHousingNeighbourInviteResponse | `BezgelorWorld.Handler.HousingHandler.NeighbourInviteResponse` |
| [ ] | `0x0515` | ClientHousingNeighbourEvict | `BezgelorWorld.Handler.HousingHandler.NeighbourEvict` |
| [ ] | `0x0518` | ClientHousingNeighbourSetPermission | `BezgelorWorld.Handler.HousingHandler.NeighbourSetPermission` |
| [ ] | `0x0529` | ClientHousingRenameProperty | `BezgelorWorld.Handler.HousingHandler.Rename` |
| [ ] | `0x052D` | ClientHousingRequestRandomResidenceList | `BezgelorWorld.Handler.HousingHandler.RandomList` |
| [ ] | `0x052E` | ClientHousingTakeMeHome | `BezgelorWorld.Handler.HousingHandler.TakeMeHome` |
| [ ] | `0x052F` | ClientHousingDoorInteraction | `BezgelorWorld.Handler.HousingHandler.DoorInteraction` |
| [ ] | `0x0531` | ClientHousingVisit | `BezgelorWorld.Handler.HousingHandler.Visit` |
| [ ] | `0x053C` | ClientHousingEditMode | `BezgelorWorld.Handler.HousingHandler.EditMode` |

## Player-to-player trading  (0/8 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x018C` | ClientP2PTradingAcceptInvite | `TradeHandler.Accept` |
| [ ] | `0x018D` | ClientP2PTradingAddItem | `TradeHandler.AddItem` |
| [ ] | `0x018F` | ClientP2PTradingCancelTrade | `TradeHandler.Cancel` |
| [ ] | `0x0190` | ClientP2PTradingCommit | `TradeHandler.Commit` |
| [ ] | `0x0191` | ClientP2PTradingDeclineInvite | `TradeHandler.Decline` |
| [ ] | `0x0192` | ClientP2PTradingInitiateTrade | `TradeHandler.Initiate` |
| [ ] | `0x0194` | ClientP2PTradingRemoveItem | `TradeHandler.RemoveItem` |
| [ ] | `0x0197` | ClientP2PTradingSetMoney | `TradeHandler.SetMoney` |

## Marketplace, auctions & CREDD  (0/3 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x0269` | ClientCreddExchangeInfoRequest | `Handler.Unknown0x0269Handler` |
| [ ] | `0x03EC` | ClientRequestOwnedCommodityOrders | `Handler.CommodityOrdersHandler` |
| [ ] | `0x03ED` | ClientRequestOwnedItemAuctions | `Handler.ItemAuctionsHandler` |

## Matching & PvP  (0/15 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x05B2` | ClientMatchingRoleCheckResponse | `BezgelorWorld.Handler.MatchingHandler.RoleCheckResponse` |
| [ ] | `0x05B4` | ClientMatchingQueueLeaveAll | `BezgelorWorld.Handler.MatchingHandler.QueueLeaveAll` |
| [ ] | `0x05B5` | ClientMatchingQueueLeave | `BezgelorWorld.Handler.MatchingHandler.QueueLeave` |
| [ ] | `0x05B6` | ClientMatchingQueueLeaveAsGroup | `BezgelorWorld.Handler.MatchingHandler.QueueLeaveAsGroup` |
| [ ] | `0x05C8` | ClientMatchingMatchReadyResponse | `BezgelorWorld.Handler.MatchingHandler.ReadyResponse` |
| [ ] | `0x05D1` | ClientMatchingMatchInitiateVoteToKick | `BezgelorWorld.Handler.MatchingHandler.InitiateVoteKick` |
| [ ] | `0x05D3` | ClientMatchingMatchInitiateVoteToSurrender | `BezgelorWorld.Handler.MatchingHandler.InitiateVoteDisband` |
| [ ] | `0x05D5` | ClientMatchingMatchInitiateLookingForReplacements | `BezgelorWorld.Handler.MatchingHandler.LookForReplacements` |
| [ ] | `0x05DA` | ClientMatchingMatchLeave | `BezgelorWorld.Handler.MatchingHandler.MatchLeave` |
| [ ] | `0x05EF` | ClientMatchingQueue | `BezgelorWorld.Handler.MatchingHandler.Queue` |
| [ ] | `0x05F3` | ClientMatchingQueueParty | `BezgelorWorld.Handler.MatchingHandler.QueueParty` |
| [ ] | `0x05F8` | ClientMatchingQueueRandom | `BezgelorWorld.Handler.MatchingHandler.QueueRandom` |
| [ ] | `0x05F9` | ClientMatchingQueueRandomParty | `BezgelorWorld.Handler.MatchingHandler.QueueRandomParty` |
| [ ] | `0x0602` | ClientMatchingStopLookingForReplacements | `BezgelorWorld.Handler.MatchingHandler.StopLookingForReplacements` |
| [ ] | `0x0606` | ClientMatchingTransferIntoMatch | `BezgelorWorld.Handler.MatchingHandler.TransferIntoMatch` |

## Duels  (0/5 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x00E8` | ClientDuelAccept | `DuelHandler.Accept` |
| [ ] | `0x00E9` | ClientDuelDecline | `DuelHandler.Decline` |
| [ ] | `0x00EA` | ClientDuelForfeit | `DuelHandler.Forfeit` |
| [ ] | `0x00EC` | ClientDuelInitate | `DuelHandler.Initiate` |
| [ ] | `0x0170` | ClientSetIgnoreDuelRequests | `DuelHandler.SetIgnore` |

## Instances & raids  (0/6 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x00D2` | ClientClosedInstanceSettings | `BezgelorWorld.Handler.InstanceHandler.ClosedSettings` |
| [ ] | `0x0153` | ClientResetSingleInstance | `BezgelorWorld.Handler.InstanceHandler.ResetSingle` |
| [ ] | `0x0163` | ClientSetInstanceSettings | `BezgelorWorld.Handler.InstanceHandler.SetSettings` |
| [ ] | `0x057C` | ClientLeavePendingRemovalInstance | `BezgelorWorld.Handler.InstanceHandler.LeavePending` |
| [ ] | `0x0719` | ClientRaidInfoRequest | `BezgelorWorld.Handler.InstanceHandler.RaidInfo` |
| [ ] | `0x07B4` | ClientResetInstances | `BezgelorWorld.Handler.InstanceHandler.ResetAll` |

## Store, rewards & account items  (0/13 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x0233` | ClientPendingAccountItemClaim | `AccountHandler.Claim` |
| [ ] | `0x03F1` | ClientAccountItemGiftToAccountFriend | `AccountHandler.GiftToFriend` |
| [ ] | `0x03F2` | ClientAccountItemGiftByIdentity | `AccountHandler.GiftByIdentity` |
| [ ] | `0x078F` | ClientDailyLoginRewardsRequest | `RewardHandler.DailyRequest` |
| [ ] | `0x07C6` | ClientAccountItemGiftReturn | `AccountHandler.GiftReturn` |
| [ ] | `0x07CC` | ClientRewardRotationsRequestUpdate | `RewardHandler.RotationsRequest` |
| [ ] | `0x07CE` | ClientRewardTrackClaimRewardPoint | `RewardHandler.Claim` |
| [ ] | `0x07CF` | ClientRewardTrackChooseTrack | `RewardHandler.Choose` |
| [ ] | `0x0828` | ClientStorefrontPurchaseAccount | `StorefrontHandler.PurchaseAccount` |
| [ ] | `0x082A` | ClientStorefrontPurchaseCharacter | `StorefrontHandler.PurchaseCharacter` |
| [ ] | `0x082D` | ClientStorefrontRequestCatalog | `StorefrontHandler.RequestCatalog` |
| [ ] | `0x082E` | ClientStorefrontRequestHistory | `StorefrontHandler.RequestHistory` |
| [ ] | `0x0839` | ClientAccountItemTake | `AccountHandler.Take` |

## Crafting & tradeskills  (0/13 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x084A` | ClientCraftingAdditive | `Additive` |
| [ ] | `0x084D` | ClientCraftingAbandon | `Abandon` |
| [ ] | `0x084E` | ClientTradeskillPickTalent | `PickTalent` |
| [ ] | `0x084F` | ClientCraftingComplexCraft | `ComplexCraft` |
| [ ] | `0x0850` | ClientCraftingSimpleCraft | `SimpleCraft` |
| [ ] | `0x0851` | ClientCraftingCraftItem | `CraftItem` |
| [ ] | `0x0852` | ClientCraftingCraftItemAutoCraft | `AutoCraft` |
| [ ] | `0x0857` | ClientTradeskillLearn | `Learn` |
| [ ] | `0x0858` | ClientTradeskillResetTalents | `ResetTalents` |
| [ ] | `0x0859` | ClientCraftingRuneSlotAdd | `RuneSlotAdd` |
| [ ] | `0x085A` | ClientCraftingRuneSlotClear | `RuneSlotClear` |
| [ ] | `0x085B` | ClientCraftingRuneInstall | `RuneInstall` |
| [ ] | `0x085C` | ClientCraftingRuneSlotReroll | `RuneSlotReroll` |

## Galactic Archive (lore)  (0/2 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x0103` | ClientGalacticArchiveUnlock | `LoreHandler.ArchiveUnlock` |
| [ ] | `0x0105` | ClientGalacticArchiveViewed | `LoreHandler.ArchiveViewed` |

## Titles  (0/1 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x078E` | ClientTitleSet | `TitleHandler` |

## Transport (taxi / vehicles)  (0/4 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x00FF` | ClientPurchaseFlightPath | `TaxiHandler` |
| [ ] | `0x0141` | ClientRapidTransport | `RapidTransportHandler` |
| [ ] | `0x01AF` | ClientVehicleDisembark | `Handler.VehicleDisembarkHandler` |
| [ ] | `0x01B0` | ClientVehicleBoard | `Handler.VehicleBoardHandler` |

## Public events & challenges  (0/3 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x00C5` | ClientChallengeChoice | `ActivityHandler.ChallengeChoice` |
| [ ] | `0x06EE` | ClientPublicEventVote | `ActivityHandler.Vote` |
| [ ] | `0x06FA` | ClientPublicEventRequestScoreboard | `ActivityHandler.Scoreboard` |

## Keybindings  (0/3 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x056F` | BiInputKeySet | `Handler.InputKeySetHandler.Save` |
| [ ] | `0x0570` | ClientRequestInputKeySet | `Handler.InputKeySetHandler` |
| [ ] | `0x0571` | ClientSetInputKeySet | `Handler.InputKeySetHandler.Select` |

## Telemetry & reporting  (0/8 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x023C` | ClientStatisticsWatchdog | `Handler.StatisticsWatchdogHandler` |
| [ ] | `0x023D` | ClientStatisticsWindowOpen | `Handler.StatisticsWindowOpenHandler` |
| [ ] | `0x023E` | ClientStatisticsGfx | `Handler.StatisticsGfxHandler` |
| [ ] | `0x023F` | ClientStatisticsConnection | `Handler.StatisticsConnectionHandler` |
| [ ] | `0x0240` | ClientStatisticsFramerate | `Handler.StatisticsFramerateHandler` |
| [ ] | `0x06C5` | ClientIncidentReport | `BezgelorWorld.Handler.BugReportHandler.Incident` |
| [ ] | `0x0830` | ClientReportBug | `BezgelorWorld.Handler.BugReportHandler.Window` |
| [ ] | `0x0831` | ClientStuck | `StuckHandler` |

## Options  (0/1 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x012B` | ClientOptions | `Handler.OptionsHandler` |

## GM, cheat & commands  (0/2 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x0096` | ClientGameCommand | `BezgelorWorld.Handler.GameCommandHandler` |
| [ ] | `0x03E0` | ClientCheat | `BezgelorWorld.Handler.ClientCheatHandler` |

## Uncategorized  (0/1 done)

| | Opcode | Message | Server handler |
|---|---|---|---|
| [ ] | `0x0459` | ClientZoneMapPing | `GroupHandler.MapPing` |

---

## Notes

- **Transport wrappers.** `ClientEncrypted` (0x0244) is a crypto envelope, not a
  feature; Openstar already wraps/unwraps it. `ClientPacked` (0x025C) and
  `ClientPackedWorld` (0x038C) are *multiplexing* wrappers that bundle several inner
  messages into one frame — implement these early, since many gameplay packets arrive
  inside them.
- **Keepalive.** Openstar sends opcode `0x0000` as an in-world keepalive; on the server
  that slot is `client_state` (StateHandler). The *pre-game* keepalive the server also
  accepts is `ClientPregameKeepAlive` (0x0241). Confirm which the real client uses in
  each phase.
- **Scope for MVP.** The login → realm → world → character-select → enter-world path is
  already complete (see the handshake notes). The next gameplay milestone needs, in
  rough order: Packed/PackedWorld unwrapping, EntityCommand/movement, EntitySelect,
  ClientEntityInteract, and the Options/combat-options packets the client sends right
  after entering the world.
