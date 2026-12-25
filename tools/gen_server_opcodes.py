"""Generate docs/SERVER_OPCODES_TODO.md from the spec index.

Usage:
    python tools/gen_server_opcodes.py docs/SERVER_OPCODES_TODO.md

Reads spec/INDEX-opcodes.tsv (one row per opcode the client registers, see
spec/INDEX.md) and lists every message the client sends: direction C2S or BOTH,
plus the transport base ids 0-2 (ping, pong, no-op), which go both ways
(spec/protocol/_TRANSPORT-PING.md). Openstar is the client, so each unchecked
box is a message it must eventually build and send.

The opcodes Openstar already sends live in the `DONE` / `PARTIAL` sets below;
edit them when you implement one, then regenerate.
"""
import csv
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
INDEX = os.path.join(ROOT, "spec", "INDEX-opcodes.tsv")
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "docs", "SERVER_OPCODES_TODO.md")

# Client -> server opcodes Openstar sends, by value.
DONE = {
    0x0592,  # LoginRequest (realm hello)
    0x058F,  # SessionAuth (world hello)
    0x0244,  # EncryptedEnvelope
    0x07E0,  # CharacterListRequest
    0x07DD,  # CharacterSelect
    0x025B,  # CharacterCreate
    0x025C,  # PlainEnvelope, which carries CharacterCreate
    0x0352,  # CharacterDelete
    0x0786,  # CharacterRename
    0x07A4,  # RealmListRefreshRequest (the character screen's realm button)
    0x07DF,  # SelectRealm (the realm-select screen)
    0x0241,  # PregameKeepAlive (while the player is there)
    0x00BF,  # LogoutRequest (camp, exit and their cancel)
    0x00C0,  # LogoutConfirm
    0x00F2,  # WorldLoaded
    0x0635,  # ControlAck: net acks every SetControlledUnit
    0x0637,  # ClientUnitCommands (SetPosition / SetRotation)
    0x063B,  # ClientOptionValue: player.moveSpeed after each 0x00F1 and on a change
    0x00DE,  # Dash (the dash keys and a double-tapped move key / headless `dash`)
    0x015C,  # KnockdownBreak (the same keys, knocked down)
    0x017E,  # Sprint (the sprint key in combat / headless `sprint`)
    0x009A,  # CastAbilitySlot (headless `cast`)
    0x04DB,  # AbilityButton (headless `press`)
    0x0001,  # Pong: net answers every server Ping
    0x015A,  # ResurrectRequest (Unit:Resurrect / headless `rez`)
    0x0185,  # TargetUnitChanged (GameLib.SetTargetUnit / headless `target`)
    0x057C,  # LeavePendingRemovalInstance (GameLib.LeavePendingRemovalInstance)
    0x07CC,  # RequestRewardRotationUpdate (GameLib.RequestRewardUpdate)
    0x0170,  # SetIgnoreDuelRequests (GameLib.SetIgnoreDuelRequests)
    0x0174,  # SetSpec (AbilityBook.SetCurrentSpec / NextSpec / PrevSpec)
    0x017A,  # ActivateToggledSpell (AbilityBook.ActivateSpell)
    0x01A2,  # CommitAmpSpec (AbilityBook.CommitEldanAugmentationSpec)
    0x00E8,  # DuelAccept
    0x00E9,  # DuelDecline
    0x00EA,  # DuelForfeit
    0x00EC,  # DuelInitiate
    0x016F,  # SetClassInnateAbilityIndex
    0x0173,  # TogglePvpFlags
    0x0799,  # PvpLeaderboardRequest
    0x00B5,  # LootMasterAssign
    0x015D,  # LootRollChoice
    0x0400,  # ConfirmPartialUnlockRequest
    0x042E,  # GroupSetLootRules
    0x082F,  # SummonVanityPet
    0x0830,  # ReportBug (GameLib.ReportBug)
    0x0105,  # GalacticArchiveSetViewed
    0x0103,  # GalacticArchiveUnlockRequest (acting on a unit with an archive article)
    0x07EA,  # SetInteraction (interacting with a service or talk unit, and ending it)
    0x0805,  # SpellInteractionResult (client-side interactions)
    0x071D,  # CinematicCameraVectorReport (the scripted cinematics)
    0x071E,  # CinematicCameraSplineReport
    0x071F,  # CinematicCameraModeOneReport
    0x0720,  # CinematicClientEvent
    0x0721,  # CinematicTransitionReady
    0x0097,  # ActivateTarget (interacting with a unit that has an activation spell)
    0x0098,  # ActivateUnit (binding at a transmat terminal)
    0x00B3,  # ActivateUnitNoSpell
    0x00E3,  # DefaultAttack (HeldKeyReport)
    0x00E4,  # TargetPlayerResurrectCast (interacting with a dead friendly player)
    0x014E,  # CorpseLootInteractRequest (chairs)
    0x014F,  # LootRequest (interacting with a corpse, collectible or drop)
    0x01AD,  # LootVacuumRequest
    0x01B0,  # VehicleBoardRequest
    0x00BE,  # VendorBuy
    0x00BB,  # VendorBuyback
    0x0166,  # VendorSell
    0x0167,  # VendorSellJunk
    0x014C,  # VendorRepair
    0x00FF,  # TaxiTravel (Unit:PurchaseFlightPath / TakeShuttle)
    0x00D7,  # ConvertResource (Unit:ConvertResource)
    0x0356,  # DialogOpened
    0x0364,  # QuestTrack
    0x035A,  # QuestAbandon (Quest:Abandon, QuestLib.AbandonAllPvPQuests)
    0x00B6,  # BankQuickMoveRequest (BagWindow right click)
    0x012A,  # ItemToSupplySatchel (BagWindow right click)
    0x0149,  # ItemDeleteRequest (DeleteItem confirm button)
    0x015E,  # ItemSalvageRequest (SalvageItem confirm button)
    0x017D,  # ItemSplitRequest (BagWindow drop)
    0x0182,  # ItemMoveRequest (BagWindow drop and right click)
    0x03B4,  # FriendshipAddByName
    0x03BC,  # FriendshipInviteRespond
    0x03C1,  # FriendshipRemoveByIdentity
    0x03B3,  # FriendshipAddByIdentity (FriendshipLib.SetType / AddByUnit / AddByGroupIndex)
    0x03C7,  # FriendshipSetNoteByIdentity (FriendshipLib.SetNote)
    0x00B8,  # FriendshipSetLock (FriendshipLib.SetLock)
    0x039E,  # FriendshipSetIgnoreStrangerInvites (FriendshipLib.SetPersonalIgnoreStrangersState)
    0x0397,  # FriendshipAccountAddByEmail (FriendshipLib.AccountAddByEmail)
    0x0398,  # FriendshipAccountAddByUpgrade (FriendshipLib.AccountAddByUpgrade)
    0x03A2,  # FriendshipAccountInviteMarkSeen (FriendshipLib.AccountInviteMarkSeen)
    0x039B,  # FriendshipSetPublicDisplayName (FriendshipLib.SetPublicDisplayName)
    0x039D,  # FriendshipAccountSetPrivateData (FriendshipLib.SetFriendPrivateData)
    0x0481,  # GuildCreate
    0x0490,  # GuildInviteRespond
    0x0416,  # GroupInvite
    0x0570,  # KeyBindingSetRequest
    0x0571,  # SetCurrentInputKeySet
    0x0192,  # P2PTradeInitiate (P2PTrading.InitiateTrade)
    0x018C,  # P2PTradeAcceptInvite (P2PTrading.AcceptInvite)
    0x018D,  # P2PTradeAddItem (P2PTrading.AddItem)
    0x0194,  # P2PTradeRemoveItem (P2PTrading.RemoveItem)
    0x0197,  # P2PTradeSetMoney (P2PTrading.SetMoney)
    0x0190,  # P2PTradeCommitToggle (P2PTrading.UnCommit)
    0x0163,  # SelectInstanceSettings (GameLib.SetInstanceSettings)
    0x0153,  # ResetSingleInstance (GameLib.ResetSingleInstance)
    0x00D2,  # CloseInstanceSettings (GameLib.OnClosedInstanceSettings)
    0x0093,  # CancelCommodityOrder (CommodityOrder:Cancel)
    0x010C,  # ShowGuildHolomark (GameLib.ShowGuildHolomark)
    0x07A5,  # PlayerLevelUpBroadcastRequest (GameLib.ReplayLevelUp)
    0x03E7,  # RequestCREDDHistory (CREDDExchangeLib.GetCREDDHistory)
    0x0267,  # CancelCREDDOrder (CREDDExchangeLib.CancelOrder)
    0x052E,  # RequestReturnHome (HousingLib.RequestTakeMeHome)
    0x0513,  # AnswerNeighborInvite (HousingLib.NeighborInviteAccept / NeighborInviteDecline)
    0x0515,  # EvictHousingNeighbor (HousingLib.NeighborEvict)
    0x04B1,  # GuildOperation (HousingLib.ReserveCommunityPlot / RemoveCommunityPlotReservation)
    0x052A,  # RequestHousingPlacedResidences (HousingLib.RequestCommunityPlacedResidencesList)
    0x0531,  # VisitHousingResidence (HousingLib.RequestVisitPlayer and the other visits)
    0x04E7,  # DepositDecorItem (HousingLib.AddItemToCrate)
    0x052C,  # RequestRandomCommunityList (HousingLib.RequestRandomCommunityList)
    0x052D,  # RequestRandomResidenceList (HousingLib.RequestRandomResidenceList)
    0x011E,  # MailDelete (MailSystemLib.DeleteMultipleMessages)
    0x05EF,  # QueueForMatch (MatchMakingLib.Queue)
    0x05F3,  # QueuePartyForMatch (MatchMakingLib.QueueAsGroup)
    0x05F8,  # QueueRandomMatch (MatchMakingLib.Queue)
    0x05F9,  # QueueRandomPartyMatch (MatchMakingLib.QueueAsGroup)
    # Built by openstar-lua as a ClientRequest and sent by the client's send_request:
    0x00B1,  # RequestActionSetChanges
    0x00C5,  # ChallengeActionRequest
    0x00F0,  # ScanBotDismiss
    0x0122,  # MailMarkRead
    0x0125,  # MailTakeAll
    0x0151,  # RespecAmps
    0x015F,  # ScanBotAction
    0x0180,  # ScanBotSummon
    0x018F,  # P2PTradeCancel
    0x0191,  # P2PTradeDeclineInvite
    0x01BA,  # ChatChannelJoinRequest
    0x01D4,  # ChatWhisperSend
    0x0255,  # CostumeSaveRequest
    0x0256,  # SetActiveCostumeIndex
    0x0269,  # RequestCREDDExchangeInfo
    0x0356,  # DialogOpened
    0x035B,  # QuestAccept
    0x035D,  # QuestComplete
    0x0360,  # QuestMentioned
    0x0365,  # QuestRetry
    0x03A1,  # FriendshipAccountInviteRespond
    0x03A7,  # FriendshipSetAccountPresenceState
    0x03AC,  # FriendshipSetPublicNote
    0x03AF,  # FriendshipAccountRemove
    0x03B7,  # FriendshipSetAutoResponseMessages
    0x03BD,  # FriendshipInvitesMarkSeen
    0x01AF,  # VehicleDisembarkRequest
    0x03E0,  # ServerConsoleCommand
    0x03E6,  # RequestCommodityInfo
    0x03EC,  # RequestOwnedCommodityOrders
    0x03ED,  # RequestOwnedItemAuctions
    0x0406,  # GroupSetFlags
    0x0408,  # GroupSetMemberFlags
    0x0411,  # GroupGotoInstance
    0x0412,  # GroupSetInstanceDifficulty
    0x041A,  # GroupInviteResponse
    0x0422,  # GroupJoinRequest
    0x0428,  # GroupKick
    0x042B,  # GroupLeave
    0x0432,  # GroupSetTargetMarker
    0x0439,  # GroupMentorAreaDialogClosed
    0x043B,  # GroupCancelMentoring
    0x043E,  # GroupAcceptMentoring
    0x0446,  # GroupPromote
    0x044A,  # GroupReadyCheckStart
    0x0453,  # GroupRequestResponse
    0x045C,  # GroupSetMemberOrder
    0x0463,  # GroupSwapMemberOrder
    0x0512,  # InviteHousingNeighbor
    0x0518,  # SetNeighborPermission
    0x0538,  # SetCommunityPrivacy
    0x05B2,  # MatchingRoleCheckResponse
    0x05B4,  # LeaveAllQueues
    0x05D1,  # MatchVoteKickInitiate
    0x05D3,  # MatchVoteSurrenderInitiate
    0x05D5,  # LookForMatchReplacements
    0x05DA,  # LeaveGame
    0x0602,  # StopLookingForMatchReplacements
    0x0606,  # TransferIntoMatch
    0x0617,  # MatchCastVoteKick
    0x0624,  # MatchCastVoteSurrender
    0x068C,  # ScanBotName
    0x06EE,  # PublicEventCastVote
    0x078E,  # SetCharacterTitle
    0x078F,  # ClaimDailyLoginRewards
    0x079E,  # ClaimPremiumLockboxKey
    0x07DC,  # RequestItemAuctions
    0x07ED,  # PetSetFlairInSlot
    0x0801,  # CancelCast
    0x082D,  # StorefrontCatalogRequest
    0x082E,  # StorefrontHistoryRequest
    0x0831,  # SupportStuck
    0x084E,  # TradeskillPickTalent
    0x0857,  # TradeskillLearn
    0x0858,  # TradeskillResetTalents
    0x085B,  # RuneInstall
}
PARTIAL = {
    0x0000,  # Ping: sent as an in-world keepalive
    0x01C3,  # ChatSend: Say lines without item/quest link formats
    0x012B,  # SetPlayerPreferenceOption: option 1 (GameLib.SetSharedChallengePreference) only
    0x0943,  # ItemUseRequest: from a bag, without the ground reticle and world-target modes
    0x07EA,  # SetInteraction: only {0, 0x65} from GameLib.OnClosedInstanceSettings
    0x03BF,  # FriendshipGetLocationsRequest: character friends only, no account friends
}

# Topic groups, first match wins: (title, regex on the spec name).
TOPICS = [
    ("Transport, login and session", r"^(Ping|Pong|NoOp)$|Envelope|^Login|^Session|Realm|^Character(List|Select|Create|Delete|Rename|NameLookup)|^CommitCharacterCustomization|^Logout|KeepAlive|^WorldLoaded$|SteamAuth|^PTR|InitiatePTR"),
    ("Movement and control", r"UnitCommands|^ControlAck$|^ZoneChanged$|^Dash$|Fall|BelowWorld|Knockdown|StunBreakout|Spline|SetWeaponSheathed|^Sprint$|^ClientOptionValue$|^Emote$|^SetInteraction$|^DialogOpened$"),
    ("Combat, spells and abilities", r"Cast|Spell|Ability|Amp|Buff|Attack|Target|Resurrect|Duel|Pvp|ActionBar|ActionSet|SetSpec|ClassInnate|ActivateToggled|ActivateTarget|ActivateUnit|InteractionResult|CombatLog"),
    ("Items, inventory, vendors and loot", r"Item|Bank|Vendor|Buyback|Loot|Costume|Salvage|SupplySatchel|ConvertResource|Corpse|EldanForge|Rune|PendingItem|PendingGift|AccountItem|ConfirmPartialUnlock|SummonVanityPet|PetSetFlair"),
    ("Quests, paths, challenges and events", r"Quest|Path|Challenge|Achievement|GalacticArchive|PublicEvent|Explorer|Scientist|Settler|Holdout|ScannerName|Fortunes|RewardTrack|RewardRotation|Cinematic|GenericMapNode|PlayerLevelUp"),
    ("Chat and social", r"Chat|Friendship|Guild|Mail|Who|ICComm|Inspect|P2PTrade|RandomRoll|PlayedTime|Report|Support|Suggestion|Survey|Bug|SetCharacterTitle|SetIgnoreDuel"),
    ("Groups, matching and instances", r"Group|Match|Queue|Instance|Raid|Leaderboard|WarParty|LeaveGame"),
    ("Housing", r"Housing|Residence|Decor|Neighbor|Community|Plug|Wallpaper|Holomark|ReturnHome"),
    ("Tradeskills and crafting", r"Tradeskill|Craft"),
    ("Marketplace, store and account", r"Commodity|Auction|Storefront|CREDD|Entitlement|TakeAccountItem"),
    ("Mounts, taxis, vehicles and pets", r"Mount|Taxi|Vehicle|RapidTransport|^Pet|PetCommand"),
    ("Client options, telemetry and debug", r"Option|Preference|KeyBinding|InputKeySet|Telemetry|Diagnostic|Profiler|Bandwidth|Performance|Console|CombatLogDisable"),
]


def load():
    with open(INDEX, encoding="utf-8", newline="") as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    out = []
    for r in rows:
        v = int(r["opcode_dec"])
        if r["direction"] in ("C2S", "BOTH") or v <= 2:
            out.append(r)
    return out


def topic(r):
    name = r["spec_name"]
    if int(r["opcode_dec"]) <= 2:
        return TOPICS[0][0]
    if not name or r["spec_status"] == "unreversed":
        return "Not yet specified"
    for title, pat in TOPICS:
        if re.search(pat, name):
            return title
    return "Other"


def box(v):
    return "[x]" if v in DONE else ("[~]" if v in PARTIAL else "[ ]")


def spec_cell(r):
    if r["spec_file"]:
        return f"[`{os.path.basename(r['spec_file'])}`](../spec/{r['spec_file']})"
    docs = [d for d in r["topic_docs"].split(",") if d and "_LEVEL-1-20-MISSING" not in d]
    if docs:
        return ", ".join(f"[`{os.path.basename(d)}`](../spec/{d})" for d in docs)
    return "-"


def main():
    rows = load()
    order = [t for t, _ in TOPICS] + ["Other", "Not yet specified"]
    groups = {t: [] for t in order}
    for r in rows:
        groups[topic(r)].append(r)
    total = len(rows)
    n_done = sum(1 for r in rows if int(r["opcode_dec"]) in DONE)
    n_part = sum(1 for r in rows if int(r["opcode_dec"]) in PARTIAL)
    n_spec = sum(1 for r in rows if r["spec_status"] != "unreversed")

    L = []
    L.append("# Client → server opcodes to implement")
    L.append("")
    L.append("> Generated by `python tools/gen_server_opcodes.py docs/SERVER_OPCODES_TODO.md` from")
    L.append("> [`spec/INDEX-opcodes.tsv`](../spec/INDEX-opcodes.tsv): every message the client")
    L.append("> registers a writer for (direction `C2S` or `BOTH`, from the client's message")
    L.append("> registry, `spec/protocol/_MACHINERY.md` section 1), plus the transport base ids 0-2. Openstar is the")
    L.append("> client, so each unchecked box is a message it must eventually build and send")
    L.append("> (and the server's reply it must parse). Do not edit the table by hand: change")
    L.append("> the `DONE` / `PARTIAL` sets in the script and regenerate.")
    L.append("")
    L.append(f"**Coverage:** {n_done} implemented, {n_part} partial, {total - n_done - n_part} to do "
             f"(of {total} client → server opcodes; {n_spec} have a spec file).")
    L.append("")
    L.append("Legend: `[x]` implemented in Openstar · `[~]` partial · `[ ]` not started. "
             "Status is the spec's: `verified`, `derived`, `complete`, or `unreversed` (no spec file yet).")
    L.append("")
    L.append("---")
    for title in order:
        items = sorted(groups[title], key=lambda r: int(r["opcode_dec"]))
        if not items:
            continue
        d = sum(1 for r in items if int(r["opcode_dec"]) in DONE)
        L.append("")
        L.append(f"## {title}  ({d}/{len(items)} done)")
        L.append("")
        L.append("| | Opcode | Message | Dir | Status | Spec |")
        L.append("|---|---|---|---|---|---|")
        for r in items:
            v = int(r["opcode_dec"])
            name = r["spec_name"] or "-"
            L.append(f"| {box(v)} | `{r['opcode_hex']}` | {name} | `{r['direction']}` | `{r['spec_status']}` | {spec_cell(r)} |")
    L.append("")
    L.append("---")
    L.append("")
    L.append("## Notes")
    L.append("")
    L.append("- **Transport wrappers.** `EncryptedEnvelope` (0x0244) is the crypto envelope every")
    L.append("  client frame travels in; Openstar already wraps it. `PlainEnvelope` (0x025C) and")
    L.append("  `WorldEnvelope` (0x038C) carry an inner frame (`spec/protocol/_MACHINERY.md`")
    L.append("  section 3, `_CIPHER.md` \"Frame boundaries\").")
    L.append("- **Keepalive.** Openstar sends `Ping` (0x0000) as an in-world keepalive; the client")
    L.append("  pings every 500 ms and expects the echo (`_TRANSPORT-PING.md`). The pre-game")
    L.append("  keepalive is `PregameKeepAlive` (0x0241).")
    L.append("- **Next milestone.** Login, realm, character select, world entry and the player's")
    L.append("  movement are done. Next are the client's replies at world entry,")
    L.append("  `ClientOptionFlags` (0x00D5) and `ClientOptionValue` (0x063B) (`_WORLD-ENTRY.md`")
    L.append("  step 7; a server may ignore both), then targeting (`TargetUnitChanged`) and")
    L.append("  interaction (`ActivateUnit`, `ActivateTarget`).")
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(L) + "\n")
    print("wrote", OUT, "rows", total, "done", n_done, "partial", n_part)


if __name__ == "__main__":
    main()
