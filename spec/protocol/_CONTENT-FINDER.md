# Content Finder: queue state and role eligibility

Client evidence: final WildStar64.exe registry, world dispatch tables and Lua bindings. See [../rules/group-finder.md](../rules/group-finder.md) for the complete end-to-end Content Finder, instance-group, bot-party, dungeon-medal, and loot-roll choreography. Widths are in wire order. A body described as empty has zero wire bits despite the one-byte native placeholder.

| Opcode | Reader | Fields | Client use |
|---|---|---|---|
| [0x05B0](0x05B0-MatchingRatedPvpState.md) | 0x1400807f0 | 1-bit enabled | Inline dispatch 0x1403f12bf stores `DAT_140c65b98 + 0x1b0`, gating rated-PvP `MatchType`s (`behavior_flags & 0x200`: `3, 4, 5, 6, 7`). |
| [0x05B8](0x05B8-MatchingEligibilityUpdate.md) | 0x14007ab50 | u32 eligibility_flags | Handler 0x1405c41c0 updates `DAT_140c65b98 + 0xa0` and own `GroupMember` `+0x98` (`MatchingMapPrerequisite.tbl` bitmask) and fires `MatchingEligibilityChanged`. |
| [0x05BC](0x05BC-MatchReadyCancel.md) | 0x14007d8e0 | Empty | Handler 0x1405c3c90 clears pending match state/timer, prints chat notice, and fires `MatchingCancelPendingGame`. |
| [0x05BE](0x05BE-MatchFinished.md) | 0x14007d8e0 | Empty | Dispatch branch 0x1403ef928 sets matching state `+0x154 = 1` (`IsFinished()`, unlocking in-instance re-queue for types with `behavior_flags & 0x100`) and fires `MatchFinished`. |
| [0x05BF](0x05BF-MatchEntered.md) | 0x14007ab50 | 14-bit game_map_id | Handler 0x1405c40e0 sets `+0x108 = game_map_id`, `+0x150 = 1` (`IsInGameInstance()`), and fires `MatchEntered`. |
| [0x05C0](0x05C0-MatchExited.md) | 0x14007d8e0 | Empty | Dispatch branch 0x1403ef942 sets `+0x150 = 0` (`IsInGameInstance() = false`, keeping `+0x10c` so [0x0606](0x0606-TransferIntoMatch.md) can return) and fires `MatchExited`. |
| [0x05C4](0x05C4-AlternateMatchReady.md) | 0x140099700 | 5 bits, u32, u32 | Backfill / replacement match-ready handler at 0x1405c3af0 (`GF 618` = 60 s timer): fires `MatchingGameReady(true)` when `+0x150 == 0` (joining an in-progress match) or `MatchingGamePendingUpdate(waiting == 0)` when `+0x150 != 0` (already inside). |
| [0x05C6](0x05C6-MatchJoined.md) | 0x14007ab50 | 14-bit game_map_id | Handler 0x1405c4140 sets `+0x108 = game_map_id`, clears pending ready-check state/timer, and fires `MatchJoined`. |
| [0x05CA](0x05CA-MatchReady.md) | 0x140099700 | 5 bits, u32, u32 | Fresh match-ready handler at 0x1405c39f0 (`GF 618` = 60 s silent-expiry timer): sets `+0xa8 = match_type`, `+0xac = waiting_allies`, `+0xb4 = waiting_enemies`, and fires `MatchingGameReady(false)`. |
| [0x05CC](0x05CC-PendingMemberUpdate.md) | 0x1400807f0 | 1-bit participant side | Handler 0x1405c3c00: true increments `+0xb0` and decrements `+0xac` if positive; false increments `+0xb8` and decrements `+0xb4` if positive. Fires `MatchingGamePendingUpdate`, passing true when both outstanding counts reach zero. |
| [0x05D9](0x05D9-MatchingPenaltyUpdate.md) | 0x1400997b0 | u32[16] penalties_ms | Handler 0x1405c0ad0 updates `DAT_140c65b98 + 0x60..+0x9c` and fires `MatchingPenaltyUpdated`. |
| [0x05DC](0x05DC-MatchLeft.md) | 0x14007d8e0 | Empty | Handler 0x1405c1850 (`this = DAT_140c65b98 + 0x108`) resets `+0x108..+0x154` (`+0x10c = 16`, `+0x110 = 16`) and fires `MatchLeft`. |
| [0x05DF](0x05DF-QueueJoined.md) | 0x1400995f0 | 5-bit selector, 32-bit count, that many u32 entries, 14 bits, u32; then 5 bits, 1 bit, u32, u32; then u32 | Handler 0x1405c0b80 populates the active queue node in `DAT_140c65b98 + 0x40`, clears `+0xa4`, and fires `MatchingJoinQueue` at 0x1405c0dcf. |
| [0x05E1](0x05E1-QueueResult.md) | 0x1400998c0 | 6-bit result, 4-bit update_code | Handler 0x1405c3d30 calls `FUN_1405c0760(mgr, update_code, NULL, 16)` (**warning:** `update_code` is a state-transition code—`2` is the no-op error code, whereas `0` or `>= 10` resets active match state and fires `MatchLeft`!) and passes `result` to `0x1405c42c0`. Special `result` `15` fires `MatchLeft`; `22` fires `MatchingRoleCheckCanceled`; `23` clears the pending timer and fires `MatchingCancelPendingGame`. |
| [0x05E3](0x05E3-QueueState.md) | 0x140099650 | 4-bit update_code, 5-bit current_match_type, 5-bit role_check_match_type, then sixteen 1-bit queued_flags | Handler 0x1405c3e40 updates queue state (`FUN_1405c0760`), clears removed queues (`MatchingLeaveQueue`), and writes `+0x10c = current_match_type` and `+0x110 = role_check_match_type` (`16` = none). |
| [0x05F1](0x05F1-RoleCheckStarted.md) | 0x1400807f0 | 1-bit roles_required | Handler 0x1405c0e90 marks `+0xa4 = 1` (`IsRoleCheckActive`) and fires `MatchingRoleCheckStarted(roles_required)` (`1` = Tank/Healer/DPS role buttons, `0` = roleless queue confirm; `ConfirmRole` sends [0x05B2](0x05B2-MatchingRoleCheckResponse.md) using `+0x110` from `0x05E3`). |
| [0x05F2](0x05F2-MatchLookingForReplacements.md) | 0x14007d8e0 | Empty | Handler 0x1405c2440 sets `+0x14c = 1` (`IsLookingForReplacements`) and fires `MatchLookingForReplacements`. |
| [0x0600](0x0600-MatchRoleCheckMemberNotice.md) | 0x140099780 | CharacterIdentity, u32 roles | Handler 0x1405c0f00 resolves `member` in `primary_group` and prints a localized role-confirmed (`roles != 0`) or role-declined (`roles == 0`) chat notice (no Lua event). |
| [0x0604](0x0604-MatchStoppedLookingForReplacements.md) | 0x14007d8e0 | Empty | Handler 0x1405c24a0 sets `+0x14c = 0`, clears `+0xa4`, and fires `MatchStoppedLookingForReplacements`. |
| [0x0628](0x0628-MatchingAverageWaitTimeUpdate.md) | 0x140082cb0 | 5-bit match_type, u32 wait_ms | Handler 0x1405c0e00 updates `queue_node + 0x48` (`GetAverageWaitTime` in seconds) and fires `MatchingAverageWaitTimeUpdated`. |

`MatchingLeaveQueue` is emitted on the client by the function containing 0x14042fee5; do not assign it to 0x0604 based on the name alone. The trigger is 0x05E3: its handler calls 0x1405c0760 with the sixteen state bits; a false bit for a previously queued category records that category as removed (0x1405c0862..0x1405c0900). The accumulated list is passed to the Lua event builder at 0x1405c0a85.

`GetEligibleRoles` (0x14076b770) reads local unit class at +0xdc and uses the seven-entry branch table at 0x14076b920. Class IDs 1, 2 and 5 get mask 5; 3, 4 and 7 get mask 6; 6 and other IDs get zero. The returned Lua list contains role indexes 0 through 2 for set bits 1, 2 and 4, respectively (loop at 0x14076b82d). `ConfirmRole` ANDs the selection with this class mask. The Lua registration sets Tank = 0, Healer = 1 and DPS = 2, so their wire masks are 1, 2 and 4.

## MatchType

Lua registration reads the name/value table at `0x140c2d410`.

- 0: `Battleground`
- 1: `Dungeon`
- 2: `Adventure`
- 3: `Arena`
- 4: `Warplot`
- 5: `RatedBattleground`
- 6: `OpenArena`
- 7: `Event`
- 8: `Shiphand`
- 9: `WorldStory`
- 10: `PrimeLevelDungeon`
- 11: `PrimeLevelExpedition`
- 12: `PrimeLevelAdventure`
- 13: `ScaledPrimeLevelAdventure`
- 14: `ScaledPrimeLevelDungeon`
- 15: `ScaledPrimeLevelExpedition`

## MatchQueueResult

Lua registration reads the name/value table at `0x140c34ce0`.

- 0: `Success`
- 1: `InGame`
- 2: `Level`
- 3: `GroupSize`
- 4: `TypeMismatch`
- 5: `OfflineGroupMember`
- 6: `Role`
- 7: `NotInGroup`
- 8: `GroupMemberMatching`
- 9: `InvalidGame`
- 10: `InvalidTeamMember`
- 11: `Left`
- 12: `Declined`
- 13: `CannotQueueSoloAndGroup`
- 14: `UnableToQueue`
- 15: `RemovedByServer`
- 16: `Kicked`
- 17: `Requeueing`
- 18: `CannotKickYourself`
- 19: `KickAlreadyActive`
- 20: `PersonalKickCooldown`
- 21: `NotQueued`
- 22: `NotConfirmingRole`
- 23: `NotWaitingToAccept`
- 24: `GlobalKickCooldown`
- 25: `CannotKickInCombat`
- 26: `OnlyOneServerGroupAllowed`
- 27: `UNUSED27`
- 28: `UNUSED28`
- 29: `SurrenderAlreadyActive`
- 30: `PersonalSurrenderCooldown`
- 31: `GlobalSurrenderCooldown`
- 32: `CannotSurrenderInCombat`
- 33: `SurrenderPermissionDenied`
- 34: `NotEligibleForRandom`
- 35: `Surrendered`
- 36: `UNUSED36`
- 37: `UNUSED37`
- 38: `DungeonPrerequisite`
- 40: `VoteKick_MustBeOnWorld`
- 41: `VoteKick_GroupLootAvailable`
- 42: `Surrender_MustBeOnWorld`
- 43: `Surrender_GroupLootAvailable`
- 44: `PrivilegeRestricted`
- 45: `GroupMemberPrivilegeRestricted`
- 46: `VoteKick_Disabled`
- 47: `InvalidRequeueType`
- 48: `PrimeLevelNotAchieved`
- 49: `RandomQueueRequired`
- 50: `CannotQueueCrossFaction`
- 51: `RequiresFullGroup`

`GetMatchQueueResultString` at 0x14076d2c0 passes nonzero values to 0x1405c42c0, which selects the localized string ID. It does not synthesize the enum names.
