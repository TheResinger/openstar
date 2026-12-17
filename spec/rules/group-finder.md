---
title: Content Finder, Bot-Assisted Group Queueing, Dungeon Instance Lifecycle, Medals, and Loot Roll Ordering (Phase 1)
status: derived
date: 2026-11-20
client_functions:
  - FUN_14007d840
  - FUN_1400807f0
  - FUN_140083b40
  - FUN_140084280
  - FUN_140099530
  - FUN_1400a2eb0
  - FUN_1400ad150
  - FUN_1400fafe0
  - FUN_140200220
  - FUN_1403b5f80
  - FUN_1403b67e0
  - FUN_1403b6de0
  - FUN_1403d9340
  - FUN_1403d9500
  - FUN_1403db050
  - FUN_1403db1f0
  - FUN_1403db4a0
  - FUN_1403db510
  - FUN_1403db610
  - FUN_1403e70d0
  - FUN_1403f3b50
  - FUN_1403f3d30
  - FUN_1403f82f0
  - FUN_1403f8590
  - FUN_140427d40
  - FUN_140428500
  - FUN_140428840
  - FUN_140428ac0
  - FUN_140428e40
  - FUN_140429180
  - FUN_140429400
  - FUN_140456960
  - FUN_1405bed30
  - FUN_1405beda0
  - FUN_1405bf1d0
  - FUN_1405bfb30
  - FUN_1405c0760
  - FUN_1405c0ad0
  - FUN_1405c0b80
  - FUN_1405c0e00
  - FUN_1405c0e90
  - FUN_1405c0f00
  - FUN_1405c13d0
  - FUN_1405c1480
  - FUN_1405c1510
  - FUN_1405c1850
  - FUN_1405c2fd0
  - FUN_1405c3360
  - FUN_1405c3500
  - FUN_1405c36e0
  - FUN_1405c3960
  - FUN_1405c39f0
  - FUN_1405c3af0
  - FUN_1405c3c00
  - FUN_1405c3c90
  - FUN_1405c3d30
  - FUN_1405c3e40
  - FUN_1405c40e0
  - FUN_1405c4140
  - FUN_1405c41c0
  - FUN_1405c4260
  - FUN_1405c4690
  - FUN_1405c47e0
  - FUN_1405c48e0
  - FUN_1405fe120
  - FUN_1405fe2f0
  - FUN_1405fefc0
  - FUN_1405ff100
  - FUN_1405ff370
  - FUN_1405ff500
  - FUN_140601d20
  - FUN_140601fb0
  - FUN_140602320
  - FUN_1406026e0
  - FUN_1406029b0
  - FUN_140602ae0
  - FUN_140602d20
  - FUN_140603380
  - FUN_140603450
  - FUN_140604b70
  - FUN_140605420
  - FUN_1406054d0
  - FUN_140606150
  - FUN_140607120
  - FUN_14063ae00
  - FUN_14063c490
  - FUN_14063c580
  - FUN_14063c670
  - FUN_14063ca30
  - FUN_14068bd60
  - FUN_14068be30
  - FUN_14068c2c0
  - FUN_1406fed70
  - FUN_1406ff290
  - FUN_1406ff510
  - FUN_1406ff680
  - FUN_1406ff820
  - FUN_1406ff970
  - FUN_14070cce0
  - FUN_14073a3e0
  - FUN_14073a930
  - FUN_14073a9c0
  - FUN_14073b8f0
  - FUN_14073b9c0
  - FUN_14073bf80
  - FUN_14073c040
  - FUN_14073c150
  - FUN_14073c570
  - FUN_14073c670
  - FUN_1407424d0
  - FUN_140742600
  - FUN_1407426d0
  - FUN_140743420
  - FUN_140743520
  - FUN_140743620
  - FUN_140743a20
  - FUN_1407445c0
  - FUN_140744610
  - FUN_140744680
  - FUN_140744720
  - FUN_140744860
  - FUN_140769400
  - FUN_140769450
  - FUN_1407694b0
  - FUN_1407697f0
  - FUN_14076a6e0
  - FUN_14076a7c0
  - FUN_14076a800
  - FUN_14076a840
  - FUN_14076a870
  - FUN_14076a9f0
  - FUN_14076ac30
  - FUN_14076b5c0
  - FUN_14076b6e0
  - FUN_14076b770
  - FUN_14076b940
  - FUN_14076bd30
  - FUN_14076c1e0
  - FUN_14076c380
  - FUN_14076c770
  - FUN_14076c7d0
  - FUN_14076c830
  - FUN_14079ef50
tables:
  - Class.tbl
  - Creature2.tbl
  - GameFormula.tbl
  - InstancePortal.tbl
  - Item2.tbl
  - ItemProficiency.tbl
  - MatchingGameMap.tbl
  - MatchingGameType.tbl
  - MatchingMapPrerequisite.tbl
  - MatchingRandomReward.tbl
  - MatchTypeRewardRotationContent.tbl
  - Prerequisite.tbl
  - PublicEvent.tbl
  - PublicEventObjective.tbl
  - RewardRotationContent.tbl
  - World.tbl
  - WorldLocation2.tbl
related_opcodes:
  - 0x0061
  - 0x00AD
  - 0x00B5
  - 0x00D2
  - 0x00D6
  - 0x00F1
  - 0x00F2
  - 0x0111
  - 0x0112
  - 0x0113
  - 0x011C
  - 0x0130
  - 0x0132
  - 0x0134
  - 0x0135
  - 0x0136
  - 0x0137
  - 0x013B
  - 0x0158
  - 0x015A
  - 0x015B
  - 0x015D
  - 0x0163
  - 0x0164
  - 0x0171
  - 0x019B
  - 0x019F
  - 0x01A0
  - 0x01B3
  - 0x025E
  - 0x0262
  - 0x0405
  - 0x0408
  - 0x0411
  - 0x0412
  - 0x0414
  - 0x0416
  - 0x041A
  - 0x041F
  - 0x0427
  - 0x042B
  - 0x042D
  - 0x0436
  - 0x0437
  - 0x044A
  - 0x044C
  - 0x0450
  - 0x0466
  - 0x0467
  - 0x0468
  - 0x0469
  - 0x0555
  - 0x057C
  - 0x0597
  - 0x0598
  - 0x0599
  - 0x05B0
  - 0x05B2
  - 0x05B4
  - 0x05B5
  - 0x05B6
  - 0x05B8
  - 0x05BC
  - 0x05BE
  - 0x05BF
  - 0x05C0
  - 0x05C4
  - 0x05C6
  - 0x05C8
  - 0x05CA
  - 0x05CC
  - 0x05D1
  - 0x05D3
  - 0x05D5
  - 0x05D9
  - 0x05DA
  - 0x05DC
  - 0x05DF
  - 0x05E1
  - 0x05E3
  - 0x05EF
  - 0x05F1
  - 0x05F2
  - 0x05F3
  - 0x05F8
  - 0x05F9
  - 0x0600
  - 0x0602
  - 0x0604
  - 0x0606
  - 0x060D
  - 0x0612
  - 0x0614
  - 0x0616
  - 0x0617
  - 0x061A
  - 0x061F
  - 0x0621
  - 0x0623
  - 0x0624
  - 0x0628
  - 0x0636
  - 0x0689
  - 0x07F2
  - 0x089F
  - 0x08A1
  - 0x08A2
  - 0x08A3
  - 0x08A5
  - 0x08A6
  - 0x0938
---

# Content Finder, Bot-Assisted Group Queueing & Dungeon Instance Flow (`WildStar64.exe` Build 16042)

This document specifies the complete client state machines, table gates, and packet choreography required to take **a real player queued with AI bots** (either solo-queued and matched with 4 bots, or pre-grouped with 1–4 bots in the open world) end-to-end through Content Finder queueing, role check, ready check, match found, instance teleport, in-instance UI (`MatchingGame`, `DungeonMedals.lua`, `PublicEventStats.lua`, boss encounter lock, death/holocrypt), Need/Greed/Pass loot rolls, leave/exit/re-queue, and instance cleanup.

Every claim carries an explicit provenance tag (`[code]`, `[table]`, `[lua]`, `[candidate]`, `[unproven]`) per [README.md](README.md). Wire-verified contracts are authoritative where cited.

---

## 1. Client Runtime Managers & World-Transfer Persistence `[code]`

Four client singletons/sub-managers cooperate across Content Finder and dungeon runs:

### 1.1 `CMatchingManager` (`DAT_140c65b98`) `[code]`

| Offset | Type | Field | Writers / Readers |
|---|---|---|---|
| `+0x40..+0x48` | RB-tree | `active_queues` (keyed by `MatchType` `0..15`) | Inserted by `0x05DF` (`FUN_1405c0b80`) & `0x05E3` (`FUN_1405c0760`); erased when `0x05E3` clears a queued bit (`FUN_1405c4dd0`). Each node holds: `+0x20` `match_type`, `+0x28..+0x30` `u32 map_ids[]`, `+0x38` `game_type_id`, `+0x3c` `is_active_match` (`1` when `match_type == current_match_type`, hiding it from `GetQueuedEntries`), `+0x40` `options` (`bit 2 = 0x04` marks `IsQueuedAsGroup` `FUN_1405bed30`), `+0x44` `join_tick` (`GetTimeInQueue` `FUN_14073b8f0`), `+0x48` `avg_wait_ms` (`0x0628` `FUN_1405c0e00`), `+0x4c` `role_mask` (`GetQueuedRoles` `FUN_14073c150`). |
| `+0x60..+0x9c` | `u32[16]` | `self_penalties_ms[16]` | Written verbatim by `0x05D9` (`FUN_1405c0ad0`); read by `GetPenalizedPartyMembers` (`FUN_14076bd30`, `* 0.001f` — **no client tick subtraction**). |
| `+0xa0` | `u32` | `matching_eligibility_flags` | Initialized by `0x025E` (`+0x4f8`, `FUN_1403b5f80`), updated by `0x05B8` (`FUN_1405c41c0`), tested against `MatchingMapPrerequisite.tbl` (`FUN_1405c3960`). |
| `+0xa4` | `u32` | `role_check_active` | Set to `1` by `0x05F1` (`FUN_1405c0e90`); cleared (`0`) by `0x05DF`, `0x05E3` (`update_code` `1, 6, 0, >=10`), `0x05E1` (`result 22/23`), `0x05BC`, `0x05C6`, `0x05C8`, `0x0604`, or ready-check timeout (`FUN_1405c4260`). Read by `MatchingGameLib.IsRoleCheckActive` (`FUN_14076a950`). |
| `+0xa8` | `u32` | `pending_match_type` | `16` = none; set by `0x05CA` (`FUN_1405c39f0`) and `0x05C4` (`FUN_1405c3af0`). Read by `GetPendingInfo` (`FUN_1407697f0`). |
| `+0xac` / `+0xb0` | `u32`, `u32` | `waiting_allies` / `accepted_allies` | Initialized by `0x05CA` (`+0xac = waiting_allies, +0xb0 = 0`) or `0x05C4` (`+0xac = waiting, +0xb0 = accepted`); adjusted by `0x05CC(1)` (`+0xac--`, `+0xb0++`, `FUN_1405c3c00`). |
| `+0xb4` / `+0xb8` | `u32`, `u32` | `waiting_enemies` / `accepted_enemies` | Initialized by `0x05CA` (`+0xb4 = waiting_enemies, +0xb8 = 0`); adjusted by `0x05CC(0)` (`+0xb4--`, `+0xb8++`). |
| `+0xc0..+0xd0` | `CTimer` | `pending_ready_timer` (`+0xd0` active ptr) | Armed for **`GF 618` (`60,000 ms`)** by `0x05CA` and `0x05C4`, callback `FUN_1405c4260`. Cancelled by `0x05C8`, `0x05BC`, `0x05C6`, `0x05E1(23)`. `IsPendingGame` (`FUN_14076a870`) returns `(+0xd0 != 0) || (+0xac != 0) || (+0xb4 != 0)`. |
| `+0x108` | `u32` | `current_game_map_id` | Set by `0x05C6` (`MatchJoined`, `FUN_1405c4140`) and `0x05BF` (`MatchEntered`, `FUN_1405c40e0`); cleared by `0x05DC` (`FUN_1405c1850`). Read by `MatchMakingEntry:IsCurrentGame` (`FUN_14073b9c0`), `TransferIntoMatch` (`FUN_14076ac30`), and `CanLookForReplacements` (`FUN_1405c1510`). |
| `+0x10c` | `u32` | `current_match_type` | `16` = none; set **only** by `0x05E3` (`param_2[1]`, `FUN_1405c3e40`), cleared to `16` by `0x05DC` or `0x05E3` (`update_code` `0` or `>=10`). Gates `LeaveGame` (`0x05DA`, `FUN_14076a9f0`), `CanVoteSurrender` (`FUN_1407694b0`), `CanLookForReplacements`, and queue locks! |
| `+0x110` | `u32` | `role_check_match_type` | `16` = none; set by `0x05E3` (`param_2[2]`). Read by `ConfirmRole` / `DeclineRoleCheck` (`FUN_1405c36e0`) when building `0x05B2`. |
| `+0x120..+0x144` | struct | Vote-kick cooldowns & active target | Cooldowns (`0x0612`/`0x060D`) and active target `CharacterIdentity` (`+0x138`/`+0x140`, `0x0614`; read by `IsVoteKickActive` `FUN_14076a980`, which needs both non-zero). `CanVoteKick` (`FUN_140769450`) is no active target and primary-group flag `0x8`; `InitiateVoteToKick` (`FUN_14076a6e0`) resolves its 1-based member index as `GroupLib.GetGroupMember` does and calls `FUN_1405c13d0`; `CastVoteKick` (`FUN_140769500`) sends `0x0617` with the target and zeroes `+0x138`/`+0x140`. |
| `+0x148` | `u32` | `vote_surrender_active` | Set to `1` by `0x0621`, cleared by `0x061F` / `0x05DC` and by `CastVoteSurrender` (`FUN_1407695b0`) after it sends `0x0624`. Read by `IsVoteSurrenderActive` (`FUN_14076a9c0`) and `CanVoteSurrender` (`FUN_1407694b0`: `+0x148 == 0 && +0x10c <= 8 && (0x116 >> +0x10c) & 1`). |
| `+0x14c` | `u32` | `looking_for_replacements` | Set to `1` by `0x05F2`, cleared by `0x0604` / `0x05DC`. Read by `IsLookingForReplacements` (`FUN_14076a840`), `CanLookForReplacements` (`FUN_1405c1510`) and `StopLookingForReplacements` (`FUN_14076abb0`: sends `0x0602` only while set and the player leads the primary group). |
| `+0x150` | `u32` | `in_game_instance` | Set to `1` by `0x05BF` (`MatchEntered`), cleared to `0` by `0x05C0` (`MatchExited`) and `0x05DC` (`MatchLeft`). Read by `MatchingGameLib.IsInGameInstance` (`FUN_14076a800`). |
| `+0x154` | `u32` | `match_finished` | Set to `1` by `0x05BE` (`MatchFinished`), cleared by `0x05DC`. Read by `MatchingGameLib.IsFinished` (`FUN_14076a7c0`) and unlocks in-instance re-queueing (`FUN_14076c830`, `FUN_1405c2fd0`)! |
| `+0x1a0` / `+0x1a8` | ptr, count | `warplot_plugs` | 16-byte records `{u8 plug_index, u32 current_health @+0x04, u32 max_health @+0x08, u32 upgrade_tier @+0x0c}` from [0x0958](../protocol/0x0958-WarplotBattleStateUpdate.md) (`FUN_1405c16d0`). `GetWarplotBattleState` (`FUN_14076a0e0`) walks them in order, skipping records whose `+0x08` is 0, and pushes `{nPlugIndex, nMaxHealth, nCurrentHealth, nUpgradeTier}`. |
| `+0x1b0` | `u32` | `unknown_1b0` | Set by `0x05B0` (`0x1403f12bf`). Read only when the queued type's `behavior_flags & 0x200 != 0`, which per the binary's table (§2.1) is `MatchType` `10` and `12` (`PrimeLevelDungeon`, `PrimeLevelAdventure`), not the PvP types: with it clear a solo queue gets `7` (`FUN_1405c47e0`, `FUN_1405c4690`) and a group queue needs exactly `teamSize` members, else `51` `RequiresFullGroup` (`FUN_1405c2fd0`). Its meaning is `[unproven]` (the earlier name `rated_pvp_enabled` came from the wrong table). |
| `+0x1b8..+0x200` | RB-trees | `map_prereq_masks` | Built at startup from `MatchingMapPrerequisite.tbl` (`0` rows in Build 16042). |

### 1.2 `CGroupManager` (`world + 0x6c10`) — Two-Slot Instance Group Model `[code]`

- Maintains **two** group pointers:
  - **`primary_group`** at `mgr + 0x40` (`world + 0x6c50`) — the group currently exposed by all `GroupLib.*` APIs.
  - **`secondary_group`** at `mgr + 0x48` (`world + 0x6c58`) — stowed permanent open-world party while inside a matchmade instance group!
- When [0x0427 GroupJoined](../protocol/0x0427-GroupJoined.md) (`FUN_140602320`) arrives:
  - **Permanent open-world group (`group.flags & 0x0001 != 0`):** it becomes `primary_group` only when there is no primary. If any primary exists (of either kind; the primary's own flags are not tested), the old `secondary_group` is destroyed and the new group is placed in `secondary_group`, with no `Group_Join` `[code]`.
  - **Temporary matchmade instance group (`(group.flags & 0x0001) == 0`):** the current `primary_group` (if any) moves to `secondary_group` (destroying any old secondary) and the new group becomes `primary_group`, firing `Group_Join`. A `group_id` of 0 leaves no primary `[code]`.
  - When [0x042D GroupLeft](../protocol/0x042D-GroupLeft.md) later removes the instance group (`primary_group`), `secondary_group` is promoted back to `primary_group` (`Group_Left(eReason)`), restoring the player's pre-queue party. A 0x042D naming the secondary destroys it silently `[code]`.
  - Corrected 2026-12-14 from `FUN_140602320` / `FUN_140602ae0` (agrees with `spec/protocol/_GROUPS.md`); the earlier text said an open-world group became primary unless the primary was an instance group.

### 1.3 What Survives [0x00AD WorldEntryPrepare](../protocol/0x00AD-WorldEntryPrepare.md) (`FUN_1403b6de0`) `[code]`

When teleporting into or out of a dungeon (`0x00AD` -> `FUN_1403b6de0` -> `FUN_1403e70d0`):

- **PERSISTS across `0x00AD`:**
  - `CMatchingManager` (`DAT_140c65b98`) — all queue nodes, `+0x108` `current_game_map_id`, `+0x10c` `current_match_type`, `+0x150` `in_game_instance`, `+0x154` `match_finished`.
  - `CGroupManager` (`world + 0x6c10`) — both `primary_group` (`+0x6c50`) and `secondary_group` (`+0x6c58`), member rosters, loot rules, and target markers.
  - `CCharacterNameCache` (`world + 0x67e8`) — all cached `(realm_id, character_id) -> name` entries.
  - `CUIManager` (`world + 0x7340`), HUD strata, and all loaded Lua addons (`ClassResources`, `ActionBarFrame`, etc.) — **never re-send [0x025E CharacterInitialize](../protocol/0x025E-CharacterInitialize.md) on `0x00AD`** (firing `"CharacterCreated"` a second time crashes `ClassResources.lua:646` because `self.xmlDoc` was nilled at initial login; see [ui-lifecycle.md](ui-lifecycle.md#4-part-a-diagnosis-why-classresourceslua646-crashes-on-warrior--how-to-prevent-it-codelua)) `[code][lua]`.
- **CLEARED / RESET on `0x00AD`:**
  - `world + 0xAA8` (`AbilityBook`, `FUN_1403baba0`), `world + 0xA90` (`location == 4` active abilities, `FUN_1403b7f50`), `world + 0x7D10` (`FUN_1403e5ae0`), `world + 0x1588` (`FUN_1403bf780`), `world + 0x10E8` (`FUN_1403c2230`), and `world + 0x1480` (`FUN_1403ba4a0`) — wiped on every `0x00AD`, while `0x019B` (`FUN_1403c9f30`) resets `world + 0x6D90` (`stanceMgr + 0x30 = 4`). Server **must** re-populate via `0x01A0` + `0x0111(location = 4, reason = 49)` (including unlocked class active innate `Spell4Base` IDs) + `0x019F` *after* `0x019B` `[code][table]`.
  - `CLootManager` (`world + 0x7d90`, `FUN_1405fe120`) — all active loot drops, Need/Greed roll windows, and Master Loot entries are wiped! (**Never** start a dungeon transfer while an uncollected boss roll is still open unless abandoning it.)
  - `CPublicEventClientManager` (`DAT_140c65b78` / `DAT_140c65980`, `FUN_140575c50`) — all active Public Events and objectives are wiped (`0x0112 PublicEventJoin` **must** be sent *after* `0x00AD`!).
  - `CHazardManager` (`DAT_140c659a8`, `FUN_1404a5f90`) & `hazards.lua` (`ChangeWorld` -> `ClearInterface()`) — all active open-world environmental hazards and underwater breath bars are wiped (the server **must** also cancel its own underwater breath-drain / hazard tick timers before `0x00AD` so a late [0x0935](../protocol/0x0935-UnitStatFloat.md) `stat = 19` or [0x010A](../protocol/0x010A-HazardStateUpdate.md) does not re-open the Breath/Hazard bar inside the dungeon; see [map-transfers.md](map-transfers.md#43-breath-meter-0x0935-unitstatfloat-stat--19--water-hazards-0x01090x010b-codetablelua)) `[code][lua]`.
  - `world + 0x6424` (`world_difficulty`) — reset to **`2`** (`None`) at `FUN_1403b6de0:3252` until the new world's [0x00F1 WorldSettings](../protocol/0x00F1-WorldSettings.md) sets `0` (`Normal`) or `1` (`Veteran`).
  - `world + 0x6768` (`pending_world_removal_timer`) — cancelled automatically (`PendingWorldRemovalCancel` fired).
  - All world `CUnit`s (`world + 0x6f30` / `+0x6f08`, including `local_player` `world + 0x78`).

---

## 2. Client Tables, Per-`MatchType` Capabilities & Phase-1 Catalog `[code][table][lua]`

### 2.1 Static Per-`MatchType` Capability Matrix (`DAT_140b51560`) `[code]`

`WildStar64.exe` indexes a 16-entry table at `DAT_140b51560` (`16` bytes/row: `{u32 matchType, u32 category, u32 option_mask, u32 behavior_flags}`), constant data in `.rdata` (file offset `0xb50560`; 12 read-only xrefs: `0x1405c1568`, `0x1405c30a0`, `0x1405c32de`, `0x1405c4787`, `0x1405c487a`, `0x14076ac6a`, `0x14076caa4`, `0x14076cb97`, `0x14076cdcc`, `0x14076cecf`, `0x14076d0d8`, `0x14076d1c4`). A `MatchType` of `16` or more reads the row before it (`DAT_140b51550` = `{0x10, 0, 0, 0}`). Values read straight from the binary `[code]`:

| `MatchType` | Lua Enum Name | `cat` | `option_mask` (`+0x08`) | `behavior_flags` (`+0x0c`) |
|---|---|---|---|---|
| `0` | `Battleground` | `2` | `0x005` | `0x030` |
| `1` | `Dungeon` | `1` | `0x115` | `0x50b` |
| `2` | `Adventure` | `1` | `0x115` | `0x00b` |
| `3` | `Arena` | `2` | `0x004` | `0x00c` |
| `4` | `Warplot` | `2` | `0x066` | `0x074` |
| `5` | `RatedBattleground` | `2` | `0x005` | `0x030` |
| `6` | `OpenArena` | `2` | `0x004` | `0x028` |
| `7` | `Event` | `2` | `0x005` | `0x030` |
| `8` | `Shiphand` | `1` | `0x185` | `0x101` |
| `9` | `WorldStory` | `1` | `0x185` | `0x001` |
| `10` | `PrimeLevelDungeon` | `1` | `0x184` | `0x209` |
| `11` | `PrimeLevelExpedition` | `1` | `0x184` | `0x001` |
| `12` | `PrimeLevelAdventure` | `1` | `0x184` | `0x209` |
| `13` | `ScaledPrimeLevelAdventure` | `1` | `0x115` | `0x00b` |
| `14` | `ScaledPrimeLevelDungeon` | `1` | `0x115` | `0x10b` |
| `15` | `ScaledPrimeLevelExpedition` | `1` | `0x185` | `0x101` |

What the client reads of them `[code]`:

- `option_mask` is ANDed with the queue options `FUN_14076c830` builds (`0x20` mercenary / `0x40` not, `0x80` not finding others, `0x100` veteran; §4.1). So `0x100` (veteran) survives on `1, 2, 8, 9, 10..15`, `0x80` on `8, 9, 10..12, 15`, `0x20` / `0x40` only on `4` (`0x066` keeps `0x20` and `0x40`); the low bits `0x001`, `0x004`, `0x010` are never set in the options built here.
- `behavior_flags` `0x001`: `TransferIntoMatch` sends `0x0606` (`FUN_14076ac30`): `1, 2, 8, 9, 10..15`.
- `0x002`: `LookForReplacements` (`FUN_1405c1510`): `1, 2, 13, 14`.
- `0x100`: a group may queue for the type from a finished match (`FUN_1405c2fd0`, else `47` `InvalidRequeueType`): `1, 8, 14, 15`.
- `0x200`: the `mgr + 0x1b0` tests (§1.1): `10, 12`.
- `0x004`, `0x008`, `0x010`, `0x020`, `0x040`, `0x400`: not read by the functions above `[unproven]`.

Corrected 2026-12-17: this table previously carried values that matched the binary only for `MatchType` `1` (and named rows by those values, e.g. Arena and the PvP types with `0x200`, Shiphand with `LookForReplacements`). The surrender mask `0x116` (`1, 2, 4, 8`, `FUN_1407694b0`) and the role requirement (`MatchType` `1` / `2`, §4.1) are constants of their own functions, not of this table.

### 2.2 Class Combat Role Eligibility (`FUN_14076b770`, `FUN_1405c36e0`) `[code][table]`

`MatchMakingLib.Roles` maps `Tank = 0` (wire bit `0x01`), `Healer = 1` (wire bit `0x02`), `DPS = 2` (wire bit `0x04`). Both `MatchMakingLib.GetEligibleRoles()` and `MatchingGameLib.ConfirmRole()` mask roles against `unit.class_id` (`unit + 0xdc`):

| `Class.tbl` ID | Class Name | Allowed Role Bitmask | Eligible Roles |
|---|---|---|---|
| `1` | Warrior | `0x05` (`1 \| 4`) | `Tank` (`0`), `DPS` (`2`) |
| `2` | Engineer | `0x05` (`1 \| 4`) | `Tank` (`0`), `DPS` (`2`) |
| `3` | Esper | `0x06` (`2 \| 4`) | `Healer` (`1`), `DPS` (`2`) |
| `4` | Medic | `0x06` (`2 \| 4`) | `Healer` (`1`), `DPS` (`2`) |
| `5` | Stalker | `0x05` (`1 \| 4`) | `Tank` (`0`), `DPS` (`2`) |
| `7` | Spellslinger | `0x06` (`2 \| 4`) | `Healer` (`1`), `DPS` (`2`) |

### 2.3 Phase-1 (L1–20 + Kel Voreth) Content Finder & Portal Catalog `[table]`

In Build 16042, `MatchMakingLib.GetMatchMakingEntries(eMatchType, bVeteran, bSkipLevelCheck)` (`FUN_14076b940`) populates `MatchMaker.lua` from `MatchingGameMap.tbl` (`flags & 0x01` enabled) joined to `MatchingGameType.tbl` (`flags & 0x01` enabled, `(flags >> 5 & 1) == bVeteran`, `(flags >> 8 & 1) == 0`):

| Category (`MatchType`) | `MGM` ID | Name | `MGT` ID (`flags`, `teamSize`, `L`) | `World` ID (`flags`, `type`) | `PublicEvent` ID (`flags`) | `Prereq` / `recIlvl` | Walk-In / Exit `InstancePortal.tbl` |
|---|---|---|---|---|---|---|---|
| **Normal Dungeon (`1`)** | **`70`** | **Protogames Academy** | `57` (`0x083`, `5`, **`L10–50`**) | `3173` (`0x141`, `11`, `rrc=17`) | **`PE 667`** (`0x2004`) | `0` / `ilvl 10` | Walk-in: `IP 170` (`L10–50`, 30m); Exit: `IP 188` |
| **Normal Dungeon (`1`)** | **`10`** | **Stormtalon's Lair** | `7` (`0x083`, `5`, **`L20–50`**) | `382` (`0x140`, `11`, `rrc=12`) | **`PE 145`** (`0x3004`) | `0` / `ilvl 20` | Walk-in: `IP 13` (`L17–20`, 35m); Exits: `IP 14`, `IP 41` |
| *Normal Dungeon (`1`, L25 in 16042)* | *`11`* | *Ruins of Kel Voreth* | *`68` (`0x083`, `5`, **`L25–50`**)* | *`1336` (`0x140`, `11`, `rrc=15`)* | *`PE 161` (`0x3004`)* | *`0` / `ilvl 25`* | *Walk-in: `IP 26` (`L22–25`, 35m); Exits: `IP 25`, `IP 42`* |
| **Expedition (`8`)** | **`72`** | **Fragment Zero!** | `58` (`0x083`, `5`, **`L6–50`**) | `3180` (`0x141`, `11`, `rrc=24`) | **`PE 680`** (`0x0004`) | `0` / `ilvl 6` | Walk-in: `IP 183/184/186/187` (`L6–9`); Exit: `IP 185` |
| **Expedition (`8`)** | **`73`** | **Outpost M-13** | `59` (`0x083`, `5`, **`L12–50`**) | `1319` (`0x140`, `11`, `rrc=19`) | **`PE 108`** (`0x0004`) | `0` / `ilvl 12` | Walk-in/Exit: scripted ship/teleporter |
| **Expedition (`8`)** | **`74`** | **Infestation** | `60` (`0x083`, `5`, **`L19–50`**) | `1232` (`0x140`, `11`, `rrc=18`) | **`PE 95`** (`0x0004`) | `0` / `ilvl 19` | Walk-in/Exit: scripted ship/teleporter |
| **Adventure (`2`)** | **`57`** | **The Hycrest Insurrection** | `48` (`0x003`, `5`, **`L15–50`**) | `1149` (`0x140`, `11`, `rrc=0`) | **`PE 419`** (`0x0005`) | `Prereq 19` (Dom) / `ilvl 15` | Walk-in: `IP 96` (`L15+`, 30m) |
| **Adventure (`2`)** | **`58`** | **Riot in the Void** | `48` (`0x003`, `5`, **`L15–50`**) | `1437` (`0x140`, `11`, `rrc=0`) | **`PE 179`** (`0x0004`) | `Prereq 18` (Exile) / `ilvl 15` | Walk-in: `IP 99` (`L15+`, 30m) |
| **Battleground (`0`)** | **`27` / `28`** | **Walatiki Temple** | `16` (`L6–14`) / `17` (`L15–29`), `10v10` | `797` (`0x110`, `5`, `rrc=27`) | **`PE 217`** | `0` / `0` | Matchmade only |
| **Battleground (`0`)** | **`99`** | **Halls of the Bloodsworn: Reloaded** | `17` (`L15–29`, `10v10`) | `3449` (`0x101`, `5`, `rrc=28`) | **`PE 877`** | `0` / `0` | Matchmade only |

> **Build 16042 Note on Ruins of Kel Voreth (`MGM 11`):** In F2P Build 16042, `MGM 11` points to `MGT 68` (`minLevel = 25`, `maxLevel = 50`), so the Content Finder UI hides `MGM 11` until **Level 25** (while walk-in portal `IP 26` opens at **Level 22**). At Level 1–20, the two Content Finder Normal Dungeons are **`MGM 70` Protogames Academy (L10+)** and **`MGM 10` Stormtalon's Lair (L20)** `[table]`. Note also that `MGT 57`, `7`, and `68` all have `MatchingGameType.flags & 0x80` set (`0x083`), meaning **cross-faction parties (`group.flags & 0x0100`) are permitted** in Build 16042 Dungeons and Expeditions, whereas `MGT 48` Adventures (`0x003`) reject cross-faction groups (`FUN_1405c2fd0` -> `Result = 50`) `[code][table]`.

### 2.4 Random Queue Rewards (`MatchingRandomReward.tbl` & `MatchTypeRewardRotationContent.tbl`) `[code][table]`

`GetMatchMakingEntries` prepends a **Random** `MatchMakingEntry` (`FUN_14073a3e0`, `map_ids` & `game_type` NULL) when `FUN_1405c3790(mgr, eMatchType, bVeteran)` is true, and the entry shows rewards from `MatchingRandomReward.tbl` (`FUN_14073b390`) and `MatchTypeRewardRotationContent.tbl` (`FUN_14073c340`). `FUN_1405c3790` checks two things:

- **The `MatchType` and veteran flag.** Battleground (`0`) and RatedBattleground (`5`) qualify only without `bVeteran`. Adventure (`2`), `13` and `14` qualify only with it. Dungeon (`1`), Shiphand (`8`) and `15` qualify either way. Every other type gets no random entry.
- **At least two eligible maps.** The type's list at `mgr + 0x220` must hold two or more rows that pass:
  - the game type's `minLevel <= level <= maxLevel` (checked even with `bSkipLevelCheck`);
  - the game type's veteran bit (`flags >> 5 & 1`) equals `bVeteran`;
  - the map's prerequisite (`FUN_1405beda0`);
  - `FUN_1405c3960`.

The list at `mgr + 0x220` is built once at startup by `FUN_1405c27f0`. It takes each offered `MatchingGameMap` row (`flags & 1`), in table order, whose offered game type (`flags & 1`) has `MatchType` `0`, `1`, `5`, `8` or `13..15`, or `2` with the veteran flag `0x20`, and files it under that `MatchType`. `MatchingGameType.flags & 0x02` plays no part.

Corrected 2026-12-15 from `FUN_1405c3790` / `FUN_1405c27f0`. The earlier text tied the random entry to `MatchingGameType.flags & 0x02`.

For `MatchType` `10..12`, each map entry also carries the world's highest prime level (`FUN_1405c3320` -> `FUN_140645690`): `min(maxPrime[World.veteranTierScalingType] - World.primeLevelOffset, World.primeLevelMax)`, an unsigned subtraction. `maxPrime[st]` is the highest `VeteranTier.primeLevel` among the rows of scaling type `st` (`1..6`, `FUN_1406454b0`).

Random rewards in build 16042:

- **Random Normal Dungeon (`MRR 2`, `matchType = 1`, `difficulty = 0`):** `Item2 92289` (*Lesser Dungeon Delver's Cache* $\times 1$), `250,000` copper (`25g`), `125,000` XP (level-scaled columns: `125,000` copper, `62,500` XP), plus `MatchTypeRewardRotationContent` `ID 3` (`rewardRotationContentIdRandomNormal = 46`) `[table]`.
- **Random Normal Adventure (`MRR 3`, `matchType = 2`, `difficulty = 0`):** `Item2 43548` (*Adventurer's Gear Bag* $\times 1$), `200,000` copper, `100,000` XP (scaled: `100,000` copper, `50,000` XP) `[table]`.
- **Random Normal Expedition (`MRR 9`, `matchType = 8`, `difficulty = 0`):** `Item2 92287` (*Lesser Shipmate's Stipend* $\times 1$), `150,000` copper, `75,000` XP (scaled: `75,000` copper, `37,500` XP) `[table]`.

---

## 3. Bot Representation & Identity Contract `[code][lua]`

For a human player to group, queue, fight, roll on loot, and inspect stats alongside 4 server-controlled AI bots without **any** client addon errors or silently dropped events, the server **must** satisfy six C++ invariants for every bot:

1. **Stable Non-Zero `CharacterIdentity` `(realm_id, character_id)` `[code]`:**
   - Every bot must have `realm_id != 0` (matching the realm's 14-bit ID) and a unique `character_id != 0` (e.g. a dedicated high or reserved synthetic `u64` range).
   - Both `FUN_140456960` (`Player` unit spawn) and `FUN_1403f8590` (name cache) reject `realm_id == 0` or `character_id == 0` `[code]`.
   - Standard 5-man dungeon party composition is **1 `Tank` (`0x0020`), 1 `Healer` (`0x0040`), and 3 `DPS` (`0x0080`)**: fill the 4 bot slots around whichever role the human player selected, choosing bot `class_id`s whose class role mask (§2.2) permits each bot's assigned role!
2. **Spawn Bots in AOI via [0x0262 RegisterWorldUnit](../protocol/0x0262-RegisterWorldUnit.md) with `unit_kind = 20` (`Player`) `[code][lua]`:**
   - **Never** spawn party bots as `unit_kind = 0` (`NonPlayer` creature) or `unit_kind = 23` (`DummyPlayer`). In `FUN_140456960` (`0x140456c10..0x140456c6a`), **only `case 0x14` (`unit_kind == 20`)**:
     1. Populates `unit + 0x1a0` (`realm_id`) and `unit + 0x1a8` (`character_id`).
     2. Calls `FUN_1403d9340` to register `(realm_id, character_id) -> unit_id` in the world player-unit map (`FUN_1403d9500`), which **`GroupLib.GetUnitForGroupMember(idx)`** (`FUN_140742600`) and **`GameLib.GetMasterLoot()`** (`FUN_1406fed70` `tLooters`) query! Without `unit_kind == 20`, `GroupDisplay.lua` cannot link party frames to live 3D units (breaking click-to-target, range-fading, buff icons, and live health/shield bars).
     3. Calls `FUN_1403f8590` to insert the bot's UTF-16 name into `world + 0x67e8` (`CCharacterNameCache`)!
3. **Seed `CCharacterNameCache` (`world + 0x67e8`) via [0x0598 CharacterNameLookupRecord](../protocol/0x0598-CharacterNameLookupRecord.md) at Group Join `[code]`:**
   - `FUN_1403f8590` has **only two callers in the entire binary**: `FUN_140456960` (`0x0262` `unit_kind == 20`) and `FUN_1403f3b50` (`0x0598` / `0x0599`). Group packets (`0x0427`, `0x0405`) **do not** populate `world + 0x67e8`!
   - Crucially, [0x08A2 LootRollChoiceNotice](../protocol/0x08A2-LootRollChoiceNotice.md) (`FUN_1403db510`), [0x08A3 LootRollResult](../protocol/0x08A3-LootRollResult.md) (`FUN_1403db610`), and `GetPenalizedPartyMembers` (`FUN_14076bd30`) all call `FUN_1403f82f0` with a **`NULL` callback (`{0, 0}`)** — if a bot's name is not already in `world + 0x67e8` (e.g., before entering the dungeon or if the bot is out of AOI), `FUN_1403f82f0` returns `0` **without even sending `0x0597`** and silently drops the loot roll event!
   - Sending `0x0598` (`status = 0`, `realm_id`, `character_id`, `name`, `origin_realm_id = realm_id`) for each bot alongside `0x0427` / `0x0405` (and answering any `0x0597` for bots with `0x0598`/`0x0599`) guarantees 100% cache coverage even before AOI spawn `[code]`.
4. **Instance `GroupInfo.flags = 0x0008` vs Open-World `GroupInfo.flags = 0x0001` `[code]`:**
   - For a **permanent open-world party** with bots, set `GroupInfo.flags = 0x0001` (`GroupLib.InInstance() == false`).
   - For a **matchmade dungeon instance group**, set **`GroupInfo.flags = 0x0008`**:
     - Bit `0` (`0x0001`) **MUST be `0`** so `GroupLib.InInstance()` (`FUN_1407424d0`) returns `true` (enabling `Instance` chat, stowing any permanent open-world group into `secondary_group`, and switching `GroupDisplayOptions.lua` to instance controls).
     - Bit `3` (`0x0008`) **MUST be `1`** so `MatchingGameLib.CanVoteKick()` (`FUN_140769450`) and `InitiateVoteToKick()` (`FUN_14076a6e0` -> `FUN_1405c13d0`) return `true` (`(*(primary_group + 8) >> 3 & 1) != 0`)!
5. **Bot `GroupMember` Flags & Level Eligibility `[code]`:**
   - `member.flags`: bit `3` (`0x0008` `bDisconnected`) **MUST be `0`** (`FUN_1405c2fd0` rejects `QueueAsGroup` with `Result = 5` `OfflineGroupMember` if any member has `0x0008` set!). Set the bot's assigned combat role bit (`0x0020` `bTank`, `0x0040` `bHealer`, or `0x0080` `bDPS`) plus `0x1000` (`bRoleLocked` in matchmade groups).
   - `member.info.level`: must lie within `[gameType.minLevel .. gameType.maxLevel]` (`10..50` for `MGM 70`, `20..50` for `MGM 10`), otherwise `FUN_1405c2fd0` rejects `QueueAsGroup` with `Result = 2` (`Level`).
   - `member.info.matching_eligibility` (`+0x20` -> `member + 0x98`): `0` (`MatchingMapPrerequisite.tbl` is empty in Build 16042).
6. **Mandatory Post-Join Companion Updates (`0x0466`, `0x0467`, `0x0469`) `[code][lua]`:**
   - Immediately after `0x0427` (or `0x0405`), send for **every** group member (human + bots):
     - **[0x0466 GroupMemberStats](../protocol/0x0466-GroupMemberStats.md)** with `phases_i_see = 1`, `phases_see_me = 1`, `level`, `effective_level`, and binary16 vitals (`GroupMember` construction leaves `member + 0xec`/`+0xf0` zeroed, causing `GroupDisplay.lua` to display a false `Group_WrongPhaseMember` warning until `0x0466` arrives!).
     - **[0x0467 GroupMemberLocation](../protocol/0x0467-GroupMemberLocation.md)** with `(realm_id, world_id, instance_key_a, instance_key_b)` and `in_group_instance` (`0` in open world, `1` inside a group dungeon). Required for `GroupLib.CanGotoGroupInstance()`, `IsMemberInGroupInstance()`, and `InInstanceWithMember()`.
     - **[0x0469 GroupMemberPositions](../protocol/0x0469-GroupMemberPositions.md)** (`15`-bit `world_id` + `(x, y, z)`) periodically whenever bots are in the same `world_id` as the player so `MiniMap.lua` / `ZoneMapLibrary.lua` draw party dots even outside AOI range.

### 3.1 Group Frame & Content Finder Role Icons / Tags & Retail Send Timing `[code][table][lua]`

#### A. Two Distinct Wire Role Bitmask Encodings `[code]`

`WildStar64.exe` uses **two** different 32-bit role encodings on the wire — a 3-bit matchmaking/invite candidate mask (`0x01 / 0x02 / 0x04`) and a 15-bit `GroupMember.flags` word (`0x0020 / 0x0040 / 0x0080` + `0x1000 bRoleLocked`), related by **`group_member_role_flags = (role_mask & 0x07) << 5`**:

| Wire Encoding | Bits (`Tank` / `Healer` / `DPS` / Lock) | Opcodes & Fields | Client Storage & Reader |
|---|---|---|---|
| **3-bit `MatchMakingLib.Roles` Mask** (`1 << eRole` for `Tank=0, Healer=1, DPS=2`) | `0x01` Tank, `0x02` Healer, `0x04` DPS *(multi-bit candidate mask allowed)* | C2S [0x041A](../protocol/0x041A-GroupInviteResponse.md) `role_mask`; C2S [0x05EF](../protocol/0x05EF-QueueForMatch.md) / [0x05F3](../protocol/0x05F3-QueuePartyForMatch.md) / [0x05F8](../protocol/0x05F8-QueueRandomMatch.md) / [0x05F9](../protocol/0x05F9-QueueRandomPartyMatch.md) `roles`; C2S [0x05B2](../protocol/0x05B2-MatchingRoleCheckResponse.md) `roles`; C2S [0x05D5](../protocol/0x05D5-LookForMatchReplacements.md) `role_mask`; S2C [0x05DF](../protocol/0x05DF-QueueJoined.md) `roles`; S2C [0x0600](../protocol/0x0600-MatchRoleCheckMemberNotice.md) `role_mask` | `0x05DF` writes `queue_node + 0x4c` (`MatchMakingEntry:GetQueuedRoles` `FUN_14073c150`). `0x0600` (`FUN_1405c0f00`) **only** prints chat feedback (`0x4b787` / `0x4b788` + `0x72a62..0x72a68`) and **never** writes `CGroupMember + 0x08` `[code][table]`. |
| **15-bit `GroupMember.flags` Word** (`0x140c39100`, unpacked by `FUN_1400fafe0`) | **`0x0020` `bTank`**, **`0x0040` `bHealer`**, **`0x0080` `bDPS`**, **`0x1000` `bRoleLocked`** | S2C [0x0427 GroupJoined](../protocol/0x0427-GroupJoined.md) `group.members[i].flags`; S2C [0x0405 GroupMemberAdded](../protocol/0x0405-GroupMemberAdded.md) `member.flags`; S2C [0x0437 GroupMemberFlagsChanged](../protocol/0x0437-GroupMemberFlagsChanged.md) `flags`; C2S [0x0408 GroupSetMemberFlags](../protocol/0x0408-GroupSetMemberFlags.md) `flags`, `changed_mask` | Written to **`CGroupMember + 0x08`** by `FUN_140607120` (`0x0427` / `0x0405`) and `FUN_140602d20` (`0x0437`). Read by `GroupLib.GetGroupMember(idx)` (`FUN_1406054d0`) `[code]`. |
| *(No role field)* | *(None)* | S2C [0x041F GroupInvited](../protocol/0x041F-GroupInvited.md) `members[]` (`GroupMemberInfo`); S2C [0x0466 GroupMemberStats](../protocol/0x0466-GroupMemberStats.md) | `GroupMemberInfo` (`FUN_140606150`) and `0x0466` (`FUN_140607490`) carry **no** role or member-flag bits (`GroupInviteDialog` displays level, name, class icon, path icon, and leader frame only) `[code][lua]`. |

#### B. What the Client Lua Reads & How Each Frame Renders Roles `[code][table][lua]`

1. **`GroupLib.GetGroupMember(nMemberIdx)` (`FUN_1407426d0` -> `FUN_1406054d0`) `[code]`:**
   - Queries `primary_group` (`world + 0x6c50`, i.e. `mgr + 0x40`). `nMemberIdx == 1` (`0` internally) returns the local player (`group + 0x68`); `2..N` return the remaining members in `(character_id, realm_id)` sorted order (`FUN_140605420`).
   - Even when the member's `CUnit` is spawned in local AOI (overriding vitals and level), `FUN_1406054d0` (`0x1406060b7..0x1406060cc`) **always** unpacks `*(uint32_t *)(member + 0x08)` via `FUN_1400fafe0(&tMember, flags, 0x140c39100, 0x0f)`, populating `tMember.bTank` (`0x0020`), `tMember.bHealer` (`0x0040`), `tMember.bDPS` (`0x0080`), `tMember.bMainTank` (`0x0100`), `tMember.bMainAssist` (`0x0200`), `tMember.bRaidAssistant` (`0x0400`), `tMember.bRoleLocked` (`0x1000`), etc.
2. **Stock 5-Player Party & Content Finder Group Frame (`GroupDisplay.xml` + `GroupDisplay.lua`) `[code][table][lua]`:**
   - `MatchMaker.lua` has **no** party-member frame of its own. When a Content Finder match forms (`0x0427` with `group.flags = 0x0008`), `FUN_140602320` installs it in `primary_group` (`world + 0x6c50`), so **`GroupDisplay.lua` renders both open-world 5-player parties and Content Finder 5-player instance groups** (whenever `not GroupLib.InRaid()`, i.e. `(group.flags & 0x0002) == 0`).
   - In `GroupDisplay.xml` (`GroupPortraitHud`, lines 51–89) and `GroupDisplay:LoadPortrait` (`GroupDisplay.lua:433-459`), the two portrait icon controls are **`Class`** (`ktInviteClassIcons[tMemberInfo.eClassId]`) and **`PathIcon`** (`ktSmallInvitePathIcons[tMemberInfo.ePathType]`), plus `Leader` (`bIsLeader`) and `Mark` (`nMarkerId`) — there is **no** role-icon sprite widget in stock `GroupPortraitHud`.
   - Instead, `GroupDisplay:DrawMemberPortrait` (`GroupDisplay.lua:855-861, 873`, polled every **`50 ms`** by `GroupUpdateTimer`) appends a localized combat-role tag onto `Name` (`wndName`) with strict **`bTank > bHealer > bDPS`** `if / elseif / elseif` precedence:
     - `tMemberInfo.bTank` -> `Group_TankTag` (`LocalizedText 451886` / `0x6e52e`: **`"$1n (Tank)"`**)
     - `elseif tMemberInfo.bHealer` -> `Group_HealerTag` (`LocalizedText 451887` / `0x6e52f`: **`"$1n (Healer)"`**)
     - `elseif tMemberInfo.bDPS` -> `Group_DPSTag` (`LocalizedText 451888` / `0x6e530`: **`"$1n (DPS)"`**)
     - `else` -> plain `tMemberInfo.strCharacterName`.
3. **Raid Frame (`RaidFrameBase.xml/lua`, `RaidFrameLeaderOptions.xml/lua`) & Addon Unit Frames `[lua]`:**
   - When `GroupLib.InRaid()` (`group.flags & 0x0002 != 0`), `GroupDisplay` hides its portraits and `RaidFrameBase.lua` renders role icon sprites **`sprRaid_Icon_RoleTank`**, **`sprRaid_Icon_RoleHealer`**, and **`sprRaid_Icon_RoleDPS`**, buckets members into `Tanks` (`tMember.bTank`), `Healers` (`elseif tMember.bHealer`), and `DPS` (`else`), and exposes role checkboxes (`SelfConfigSetAsNormTank` / `Healer` / `DPS` and leader `SetTankBtn` / `SetHealBtn` / `SetDPSBtn` + `LockAllRolesBtn`) backed by `GroupLib.SetRoleTank` / `SetRoleHealer` / `SetRoleDPS` / `SetRoleLocked` ([0x0408](../protocol/0x0408-GroupSetMemberFlags.md)). When `tMemberData.bRoleLocked` (`0x1000`) is `true`, `RaidFrameBase:UpdateRaidOptions` (`line 822`) hides the player's self-role buttons.
   - Third-party retail unit-frame replacements (e.g. `VinceRaidFrames`) read the exact same `GroupLib.GetGroupMember(idx)` keys (`bTank`, `bHealer`, `bDPS`, `bRoleLocked`) to draw role icons on 5-player party and raid frames alike.
4. **`Group_MemberFlagsChanged` (`0x0437`) Delta Table & `Group_RaidRoleLock` Chat Side Effect `[code][lua]`:**
   - `FUN_140602d20` builds `tChangedFlags` from `flags ^ old_flags` (`true` = bit flipped, `false` = bit unchanged). `GroupDisplay:OnGroupMemberFlags` (`GroupDisplay.lua:1254-1267`) posts **`Group_RaidRoleLock`** / **`Group_RaidRoleUnlock`** to chat whenever `tChangedFlags.bRoleLocked` is `true` on `nMemberIndex == 1`, whereas setting `0x1000` (`bRoleLocked`) directly in `0x0427` / `0x0405` fires `Group_Join` / `Group_Add` without triggering that raid-lock chat line.

#### C. When Retail Sends Role Messages Across Group & Content Finder Flows

1. **Open-World Party Invite (`0x0416` -> `0x041F` -> `0x041A` -> `0x0427` / `0x0405`):**
   - Stock `GroupDisplay.lua:519` calls `GroupLib.AcceptInvite()` with no arguments, sending `0x041A GroupInviteResponse(accept = 1, role_mask = 0)` `[code][lua]`.
   - Server sends `0x0427 GroupJoined` to newly grouped players and `0x0405 GroupMemberAdded` to already-grouped members with `(member.flags & 0x00E0) == 0` and `bRoleLocked = 0`, so open-world party portraits display plain character names (`"$1n"`) `[code][lua]`. If an addon supplies `tRoles` (`0x041A.role_mask != 0`), `(role_mask & 0x07) << 5` maps to `0x0020/0x0040/0x0080` (whether retail normalized multi-bit `0x041A.role_mask` to a single bit or stored the mask as-is is `[unproven]`).
2. **Manual Role / Lock Toggles (`0x0408` -> `0x0437`) & Leadership Promotion (`0x0446` -> `0x0447` + `0x0437`):**
   - Stock 5-player party UI (`GroupDisplay.lua`, `GroupDisplayOptions.lua`, `ContextMenuPlayer.lua`) has **no** button calling `GroupLib.SetRole*` `[lua]`; manual C2S `0x0408` role updates originate from `RaidFrameBase` / `RaidFrameLeaderOptions` (which send separate single-bit `0x0408` packets to clear the old role bit and set the new role bit), `/psetRoleTank` (`0x560bd`), `/psetRoleHealer` (`0x560bc`), `/psetRoleDps` (`0x560bb`), `/psetRoleLocked` (`0x560c6`), or third-party addons `[code][table][lua]`.
   - When permitted (self when `(member.flags & 0x1000) == 0`, or leader / `bRaidAssistant` `0x0400` in open-world groups; rejected in Content Finder matchmade groups where `bRoleLocked = 0x1000` is enforced), the server updates member flags and broadcasts **`0x0437 GroupMemberFlagsChanged`** (`from_promotion = 0`) with the full updated `flags` word to all group members `[code]`. On leadership promotion (`0x0446`), the server sends `0x0437` (`from_promotion = 1`) updating permission bits (`0x0002`, `0x0004`, `0x2000`) while preserving `0x00E0` role bits `[code][lua]`.
3. **Content Finder Role Check & Queue Wait (`0x05F3`/`0x05F9`/`0x05D5` -> `0x05E3` + `0x05F1` -> `0x05B2` -> `0x0600` -> `0x05DF`):**
   - `MatchMakingLib.DoesGroupMeetRequirements` (`FUN_1405c2fd0`) does **not** check `member.flags & 0x00E0` `[code]` — open-world party members do not need pre-set party roles before calling `QueueAsGroup`.
   - During a group role check (`0x05F1`), each member submits a 3-bit candidate mask in `0x05B2` (`0x01 | 0x02 | 0x04`); the server broadcasts **`0x0600 MatchRoleCheckMemberNotice`** (`"$1n has selected: $2n"`, `0x4b788` + `0x72a62..0x72a68`) for chat feedback and sends **`0x05DF QueueJoined`** (`roles` -> `GetQueuedRoles`) once all members confirm `[code][table]`. Because `0x05B2` carries multi-role candidate masks (e.g. `Tank | DPS = 0x05`) and `GroupDisplay.lua` uses `if bTank elseif bHealer elseif bDPS`, a single assigned role per member is resolved at match formation rather than by `0x0600`/`0x05DF` (whether retail ever echoed candidate bits onto open-world `member.flags` via `0x0437` during queue wait is `[unproven]`; leaving open-world `member.flags` untouched until `0x0427` avoids collapsing `Tank | DPS` into `"$1n (Tank)"` while waiting in queue).
4. **Content Finder Match Formation (`0x05CA` -> `0x05C8` -> `0x0427 GroupJoined` + `0x0466`):**
   - When a matchmade group is formed, the server sends **`0x0427 GroupJoined`** (`group.flags = 0x0008`, stowing any open-world party in `secondary_group` with its original unlocked `member.flags` preserved) in which each `group.members[i].flags` already contains the matchmaker's **single assigned role bit ORed with `0x1000` (`bRoleLocked`)**: **`0x1020`** (`1` Tank), **`0x1040`** (`1` Healer), and **`0x1080`** (`3` DPS) for role-checked `Dungeon` / `Adventure` matches (or `0` role bits for roleless `Shiphand` / `Battleground` matches), followed immediately by `0x0466` `[code][lua]`.
5. **In-Progress Backfill Replacement (`0x05D5` -> `0x05F1`/`0x05B2`/`0x0600` -> `0x05C4` -> `0x0405` / `0x0427` / `0x0437`):**
   - Existing instance-group members receive **`0x0405 GroupMemberAdded`** with `member.flags = assigned_role_bit | 0x1000` (plus `0x0466`), while the joining replacement receives **`0x0427 GroupJoined`** with all current members' `assigned_role_bit | 0x1000` (plus `0x0466`) `[code][lua]`. If a surviving member flexed to a different assigned role during the `0x05D5` role check so the matchmaker could backfill a different slot, the server updates that survivor's `GroupMember.flags` in-place via **`0x0437 GroupMemberFlagsChanged`** (`new_role_bit | 0x1000`, `from_promotion = 0`) when the replacement joins `[code]`.
6. **Match Leave (`0x042D GroupLeft` on `instance_group`):**
   - Sending `0x042D` (`reason = 3` / `4` / `5` / `6`) for `instance_group_id` causes `FUN_140602ae0` to destroy `primary_group` and promote stowed `secondary_group` back into `primary_group`, automatically restoring the pre-queue open-world party's unlocked `member.flags` without needing a new `0x0427` or `0x0437` `[code]`.

---

## 4. Queueing, Role Check & Group Ready Check `[code][lua]`

### 4.1 Solo Queue vs Party-with-Bots Queue (`FUN_14076c830`) `[code]`

`MatchMaker.lua` calls either `MatchMakingLib.Queue(arEntries, tOptions)` (`FUN_14076c770` -> `FUN_14076c830(L, 0)`) or `MatchMakingLib.QueueAsGroup(arEntries, tOptions)` (`FUN_14076c7d0` -> `FUN_14076c830(L, 1)`).

Both return the `MatchQueueResult` as a number; on `6` (`Role`) the native also raises generic error `0x57` (`FUN_1403cc530`, text `0x4b204`).

1. **Arguments.** `FUN_14073a630` collects the `Game.MatchMakingEntry` userdata of argument 1's array part (others skipped); none gives `9` (`InvalidGame`). `FUN_1405bf1d0` needs argument 2 to be a table (else `9`) and reads `bAsMercenary`, `bVeteran` and `bFindOthers` only when they are booleans, `arRoles` only when it is a table (bit `n` for each value `n < 3`), and `nPrimeLevel` only when it is a number; missing fields are 0.
2. **Sort.** With two entries or more, `FUN_14076d3a0` sorts them (a sort of indices, `FUN_14001fec0`, through the trampoline `0x14004f5f0`) by `FUN_14076d340`: `MatchType`, then the veteran flag (`entry + 0x04 != 0`), then whether the entry has a map (`+0x10`), then whether it has a game type (`+0x18`), each without before with. The order of entries it holds equal is `[unproven]`.
3. **Random entries** (no map, no game type), each `MatchType` once (later random entries of a type already taken are skipped, and pass 4 skips the type too). The entry's veteran flag replaces `bVeteran` for this and every later request. Solo: no current match or a finished one, and no pending game (`+0xd0`, `+0xac`, `+0xb4`), else `1` (`InGame`); an entry of the type that is not the current match's (`FUN_1405bfb30`) gives `14` (`UnableToQueue`); `MatchType` `1` / `2` with no roles gives `6`; else [0x05F8 QueueRandomMatch](../protocol/0x05F8-QueueRandomMatch.md) `{type, options, roles}`. As a group the same, after a first test that the match is over (`+0x10c == 16` or `+0x154`) and the player leads the primary group (the member at `group + 0x68` has the leader identity `group + 0x10` / `+0x18`), else `7` (`NotInGroup`); it sends [0x05F9 QueueRandomPartyMatch](../protocol/0x05F9-QueueRandomPartyMatch.md).
4. **Map and game-type entries**, in runs of consecutive entries of one `MatchType`: for `3`, `4`, `6` the run keeps the last entry's game type id (`*entry+0x18`), for the others it collects the map ids (`*entry+0x10`) without duplicates; an entry with only the other pointer is ignored. Each run (as a group first the leader test, else `7`) is validated by `FUN_1405c48e0(mgr, &type = 16, gameId, maps, asGroup)`, which fills in `type`:
   - the game type (`FUN_1405c47e0`), when there is one: `MatchingGameType` row missing or without flag `0x1` `9`; `type = row.matchTypeEnum`; solo the player's level (`unit + 0x38`) outside `[minLevel, maxLevel]` `2`, behaviour `0x200` with `mgr + 0x1b0` clear `7`; as a group `FUN_1405c2fd0(mgr, type, row, null)`; then `type == 3` solo `7`; a type other than the row's `4`;
   - each map (`FUN_1405c4690`): `MatchingGameMap` row or its game type missing / not offered `9`; solo the level `2`, the map's prerequisite (`FUN_1405beda0`) `38` (`DungeonPrerequisite`), the manager's hold-back (`FUN_1405c3960`, `MatchingMapPrerequisite.tbl`) `44`, behaviour `0x200` with `mgr + 0x1b0` clear `7`; as a group `FUN_1405c2fd0(mgr, type, row, map)`; then as for the game type;
   - then not free `1`, already queued `14`.
   A run that passes is sent as [0x05EF QueueForMatch](../protocol/0x05EF-QueueForMatch.md) / [0x05F3 QueuePartyForMatch](../protocol/0x05F3-QueuePartyForMatch.md) `{type, maps, gameId, options, roles, prime_level}`, `prime_level = min(nPrimeLevel, FUN_1405c3360(maps))` (per map: its game type's `MatchType` in `10..12` gives its world's highest prime level, `min(DAT_140c7e6a4[World.veteranTierScalingType] - World.primeLevelOffset, World.primeLevelMax)` where `DAT_140c7e6a4` is the highest `VeteranTier.primeLevel` per scaling type (`FUN_1406454b0`), any other map 0; the lowest over the maps, 0 without maps); `MatchType` `1` / `2` with no roles gives `6` instead.
5. **`DoesGroupMeetRequirements` (`FUN_1405c2fd0(mgr, type, gameType, map)`):** no primary group `7`; a game type of another type `4`; a map without a game type `9`; a cross-faction group (`group.flags & 0x100`) for a game type without `matchingGameTypeEnumFlags & 0x80`, or for any `Adventure` (`2`), `50` (`CannotQueueCrossFaction`); fewer than 2 members `3` (`GroupSize`) unless `Shiphand` (`8`) from a finished match; behaviour `0x200` with `mgr + 0x1b0` clear and a member count other than `teamSize` `51` (`RequiresFullGroup`); `Arena` (`3`) needs exactly `teamSize` (else `3`) and the arena team of that size (`FUN_1405846c0`, team type 4 / 5 / 6 for sizes 2 / 3 / 5, `+0x2fc` set, else `10`); other types more members than `teamSize` `3`; the map's prerequisite `38`; each member (own row first, then the others) missing `10`, disconnected (`flags & 0x8`) `5`, outside the hold-back mask (`member + 0x98`) `45`, level (the live unit's when known, else `member + 0x78`) outside the range `2`, not in the arena team `10`; finally, from a finished match, a type without behaviour `0x100` `47` (`InvalidRequeueType`).
6. **Result.** Every failure is remembered and later successes do not clear it; the last run's own failure wins; with nothing sent and the last outcome 0, `14`. Quirk: the "last outcome" register starts as `bVeteran` (`0x14076c908`), so a call in which no entry leads to a request returns `0` when `bVeteran` is true.
7. **`options`:** `(bAsMercenary ? 0x20 : 0x40) | (veteran ? 0x100 : 0) | (!bFindOthers ? 0x80 : 0)`, ANDed with `DAT_140b51560[type].option_mask` (§2.1). For `Dungeon` (`0x115`) **`options` is `0x000`** (`0x100` for veteran); for `Shiphand` (`0x185`) "Do not find others" arrives as **`0x080`**; no separate group bit is sent `[code]`.

### 4.2 Content Finder Role Check Flow (`0x05E3` -> `0x05F1` -> `0x05B2` -> `0x0600`) `[code][lua]`

- **Solo Queue (`0x05EF` / `0x05F8`):** No role check occurs. Server validates eligibility (sending [0x05E1 QueueResult](../protocol/0x05E1-QueueResult.md) with **`update_code = 2`** on failure!) and on success sends:
  1. [0x05DF QueueJoined](../protocol/0x05DF-QueueJoined.md) (`is_group_queue = 0`, `wait_ms = 0`, `avg_wait_ms`, `role_mask`) -> inserts queue node, clears `+0xa4`, closes `Creature2 42408` interaction if open (`GF 838`), prints chat notice, and fires `MatchingJoinQueue`.
  2. [0x05E3 QueueState](../protocol/0x05E3-QueueState.md) (`update_code = 2`, `current_match_type = 16`, `role_check_match_type = 16`, `queued_flags[matchType] = 1`).
  3. Optional [0x0628 MatchingAverageWaitTimeUpdate](../protocol/0x0628-MatchingAverageWaitTimeUpdate.md) (`match_type`, `avg_wait_ms`).
- **Party Queue with Bots (`0x05F3` / `0x05F9`, human is leader):**
  - Because the human leader already submitted their own `role_mask` in `0x05F3` / `0x05F9`, **do not send `0x05F1` back to the leader** (`ConfirmRole.lua` is for non-initiating members, or for `0x05D5 LookForReplacements` which carries no role mask!).
  - Have each bot confirm its role (`1 = Tank`, `2 = Healer`, `4 = DPS`) by sending **[0x0600 MatchRoleCheckMemberNotice](../protocol/0x0600-MatchRoleCheckMemberNotice.md)** (`member = bot_identity`, `role_mask = bot_role_mask`) for each bot (either immediately or staggered 200–600 ms). `FUN_1405c0f00` prints `"$1n has selected: $2n"` (`LocalizedText` `0x4b788` + `0x72a62..0x72a68`, or `"$1n has not selected a role."` `0x4b787` when `0`) in chat without modifying `CGroupMember + 0x08` `[code][table]`.
  - If simulating a brief role-check window before queue entry, send `0x05E3(update_code = 2, current_match_type = 16, role_check_match_type = 1, queued_flags = [0..0])` first, emit each bot's `0x0600`, and then transition into the queue via **`0x05DF` (`is_group_queue = 1` — sets `node.options |= 0x04` so `IsQueuedAsGroup` is `true`!)** + **`0x05E3` (`role_check_match_type = 16`, `queued_flags[1] = 1`)** `[code]`.
- **Role Check Prompted to Human (`0x05D5 LookForReplacements` or bot-initiated queue):**
  1. **Order is mandatory:** send [0x05E3 QueueState](../protocol/0x05E3-QueueState.md) (`update_code = 2`, `current_match_type`, **`role_check_match_type = matchType`**) **before** [0x05F1 RoleCheckStarted](../protocol/0x05F1-RoleCheckStarted.md) (`roles_required = 1` for `Dungeon`/`Adventure`, `0` for `Shiphand`/`Battleground`), because `ConfirmRole.lua` sends [0x05B2 MatchingRoleCheckResponse](../protocol/0x05B2-MatchingRoleCheckResponse.md) reading `match_type` from `DAT_140c65b98 + 0x110` (`FUN_1405c36e0`)!
  2. When the human clicks Accept (`0x05B2` with `roles != 0, accept = 1`), echo `0x0600(human_identity, roles)` and complete queue/replacement entry (`0x05DF` + `0x05E3` or `0x05F2`).
  3. When the human clicks Cancel (`0x05B2` with `roles = 0, accept = 0`) or times out, send `0x0600(human_identity, 0)` + `0x05E1(result = 12 Declined, update_code = 2)` + `0x05E3(update_code = 1, role_check_match_type = 16)` -> clears `+0xa4` and fires `MatchingRoleCheckCanceled` `[code][lua]`.

### 4.3 Manual Group Ready Check (`/readycheck`, `0x044A` -> `0x044C`) `[code][table][lua]`

Distinct from the matchmaking role/ready check, a party leader or raid assistant can run a manual Group Ready Check (`RaidFrameReady.lua`, `GroupDisplay.lua`) before queueing or pulling a boss:

1. Client calls `GroupLib.ReadyCheck(strMessage)` -> sends [0x044A GroupReadyCheckStart](../protocol/0x044A-GroupReadyCheckStart.md) (`group_id`, `message`).
2. Server clears previous ready flags on all 5 members via [0x0437 GroupMemberFlagsChanged](../protocol/0x0437-GroupMemberFlagsChanged.md) (clearing bits `0x4800` = `bHasSetReady 0x4000 | bReady 0x0800`), sets `(0x4000 | 0x0800)` on the initiator, and broadcasts [0x044C GroupReadyCheckStarted](../protocol/0x044C-GroupReadyCheckStarted.md) (`group_id`, `initiator`, `message`).
3. Client starts a **`GF 1128` (`15,000 ms`)** local timer (`IsReadyCheckOnCooldown`) and pops the Ready prompt on non-initiators (who reply with [0x0408 GroupSetMemberFlags](../protocol/0x0408-GroupSetMemberFlags.md)).
4. Bots immediately answer Ready: server broadcasts `0x0437` for each bot with **`flags |= 0x4800`** (`bHasSetReady | bReady`)! Once all 5 members have `0x4000` (`bHasSetReady`) set, `RaidFrameReady.lua` reports the ready-check summary early without waiting out the 15 seconds `[code][table][lua]`.

### 4.4 Leaving Queue (`0x05B5` / `0x05B6` / `0x05B4`) `[code]`

- Solo leave (`MatchMakingEntry:LeaveQueue` `FUN_14073bf80`): requires `IsQueuedAsGroup == 0` and `!IsPendingGame()`, sends [0x05B5 LeaveQueue](../protocol/0x05B5-LeaveQueue.md) (`match_type`).
- Group leave (`MatchMakingEntry:LeaveQueueAsGroup` `FUN_14073c040`, gated by `CanLeaveQueueAsGroup` `FUN_14076b5c0` = must be group leader, `IsQueuedAsGroup == 1`, `!IsPendingGame()`): sends [0x05B6 LeaveQueueAsGroup](../protocol/0x05B6-LeaveQueueAsGroup.md) (`match_type`).
- Leave all (`MatchMakingLib.LeaveAllQueues` `FUN_14076c730`): sends [0x05B4 LeaveAllQueues](../protocol/0x05B4-LeaveAllQueues.md).
- **Server response:** send [0x05E3 QueueState](../protocol/0x05E3-QueueState.md) (`update_code = 2`, `queued_flags[matchType] = 0`). `FUN_1405c0760` detects the `1 -> 0` transition, removes the `QueueNode`, and fires `MatchingLeaveQueue` `[code]`.

---

## 5. Match Found & Pending Ready Check (`0x05CA` / `0x05CC` / `0x05C8`) `[code][table][lua]`

When the server's matchmaker pairs the human player with 4 bots (either from solo queue + 4 bots, or pre-made party with bots + remaining bots):

```mermaid
sequenceDiagram
    participant C as Human Client
    participant S as Server (+ 4 Bots)
    S->>C: 0x05CA MatchReady (match_type=1, waiting_allies=5, waiting_enemies=0)
    Note over C: Arms 60s timer (GF 618), +0xac=5, +0xb0=0<br/>Fires MatchingGameReady(false)
    S->>C: 4x 0x05CC PendingMemberUpdate (is_ally=1) [for the 4 bots]
    Note over C: +0xac = 1 (>0!), +0xb0 = 4<br/>MatchMaker shows 4/5 Ready + Yes/No buttons
    C->>S: 0x05C8 MatchReadyResponse (accepted=1)
    Note over C: Cancels 60s timer (+0xd0=0); keeps +0xac=1
    S->>C: 0x05CC PendingMemberUpdate (is_ally=1) [5th ally = human]
    Note over C: +0xac = 0, +0xb0 = 5 -> MatchingGamePendingUpdate(true)
    S->>C: Match Join + World Transfer (§6)
```

### Critical Rules for `0x05CA`, `0x05CC`, and `0x05C8` `[code][table][lua]`

1. **Keep `waiting_allies >= 1` until the human sends `0x05C8(1)` `[code]`:**
   - Send [0x05CA MatchReady](../protocol/0x05CA-MatchReady.md) with `{match_type = 1, waiting_allies = 5, waiting_enemies = 0}`.
   - Have the 4 bots accept (immediately or staggered over 0.3–1.5 s) by sending **four** [0x05CC PendingMemberUpdate](../protocol/0x05CC-PendingMemberUpdate.md) (`is_ally = 1`) packets. Each `0x05CC(1)` increments `accepted_allies` (`+0xb0`: `0 -> 4`) and decrements `waiting_allies` (`+0xac`: `5 -> 1`).
   - **Do NOT send the 5th `0x05CC(1)` before receiving the human's [0x05C8 MatchReadyResponse](../protocol/0x05C8-MatchReadyResponse.md)!** If `+0xac` reaches `0` prematurely, `FUN_1405c3c00` fires `MatchingGamePendingUpdate(true)` ("All players ready") before the human has clicked Yes!
   - Conversely, if the human clicks Yes *before* all 4 staggered bots have accepted (`+0xac > 0` inside `FUN_1405c3500`), `FUN_1405c3500` cancels the 60 s timer (`+0xd0 = 0`) and sends `0x05C8(1)` **without** clearing `+0xa8..+0xb8`, so `IsPendingGame()` stays `true` (`+0xac != 0`) while `MatchMaker.lua` displays the live `"Waiting on other players"` progress bar until the remaining bot `0x05CC(1)` packets arrive `[code][lua]`.
2. **Silent 60-Second Client Timeout (`GF 618 = 60,000 ms`) `[code][table]`:**
   - `0x05CA` (`FUN_1405c39f0`) and `0x05C4` (`FUN_1405c3af0`) arm `pending_ready_timer` (`+0xc0`) for **`GameFormula 618` `dataint0 = 60,000 ms`**.
   - When 60 seconds elapse locally without `0x05C8`, `FUN_1405c4260` clears `+0xa4..+0xb8` and fires `MatchingCancelPendingGame` locally **without sending `0x05C8(accepted = 0)` to the server**!
   - The server **must** run its own 60-second ready-check timer; if the human declines (`0x05C8(0)`) or times out, send [0x05BC MatchReadyCancel](../protocol/0x05BC-MatchReadyCancel.md) (or `0x05E1(result = 23, update_code = 2)`), `0x05E3` clearing the queue bit, and optional [0x05D9 MatchingPenaltyUpdate](../protocol/0x05D9-MatchingPenaltyUpdate.md) `[code]`.
3. **Backfill / In-Progress Ready Check ([0x05C4 AlternateMatchReady](../protocol/0x05C4-AlternateMatchReady.md)) `[code]`:**
   - Used when inviting a replacement into an already-running dungeon (`{match_type, waiting_count, accepted_count}`):
     - On the replacement player outside (`+0x150 == 0`), `FUN_1405c3af0` fires `MatchingGameReady(true)` (`bInProgress = true`).
     - On players already inside the dungeon (`+0x150 != 0`), `FUN_1405c3af0` suppresses the Yes/No popup and fires `MatchingGamePendingUpdate(waiting_count == 0)` instead `[code]`.

---

## 6. Match Join & Dungeon Entry Teleport `[code][table][lua]`

Once the human sends `0x05C8(accepted = 1)` and all 4 bots are accepted, the server transitions the player into the dungeon instance in **two phases** (pre-transfer match/group binding, then standard world transfer + post-load `MatchEntered`):

### 6.1 Phase A — Instance Group & Match Binding (Before `0x00AD`) `[code]`

1. **[0x0427 GroupJoined](../protocol/0x0427-GroupJoined.md)** (`instance_group`):
   - `self`: human player's `CharacterIdentity`.
   - `info.group_id`: new 64-bit `instance_group_id` (distinct from any permanent open-world `group_id`).
   - `info.flags`: **`0x0008`** (`0x0001` clear -> `InInstance() == true` & stows any open-world party into `secondary_group`; `0x0008` set -> `CanVoteKick() == true`).
   - `info.max_size`: `5`.
   - `info.loot_rule`: `1` (`RoundRobin`), `threshold_rule`: `2` (`NeedBeforeGreed`), `threshold_quality`: `2` (`Average` / Green) or `3` (`Good` / Blue), `harvest_rule`: `0` (`RoundRobin`).
   - `info.members[5]`: human + 4 bots, each with `flags = role_bit | 0x1000` (`0x1020` Tank, `0x1040` Healer, `0x1080` DPS) and `order = 1..5`.
   - `info.leader`: set to the **human player's `CharacterIdentity`** (recommended when paired with 4 bots so `GroupLib.AmILeader()` is `true`, allowing the human to set target markers, run `/readycheck`, and click `LookForReplacements` if a bot is kicked!).
2. **4x [0x0598 CharacterNameLookupRecord](../protocol/0x0598-CharacterNameLookupRecord.md)** (`status = 0`, bot `realm_id`, `character_id`, `name`, `origin_realm_id = realm_id`) -> seeds `world + 0x67e8` immediately (§3).
3. **5x [0x0466 GroupMemberStats](../protocol/0x0466-GroupMemberStats.md)** (`phases_i_see = 1`, `phases_see_me = 1`, vitals, `level`, `effective_level`) + **5x [0x0467 GroupMemberLocation](../protocol/0x0467-GroupMemberLocation.md)** (`world_id = dungeon_world_id`, `in_group_instance = 1`).
4. **[0x05C6 MatchJoined](../protocol/0x05C6-MatchJoined.md)** (`game_map_id` = e.g. `70` for Protogames Academy or `10` for Stormtalon's Lair):
   - Sets `DAT_140c65b98 + 0x108 = game_map_id`, cancels `pending_ready_timer`, clears `+0xa4..+0xb8`, and fires `MatchJoined` `[code]`.
5. **[0x05E3 QueueState](../protocol/0x05E3-QueueState.md)** (`update_code = 2`, **`current_match_type = 1`**, `role_check_match_type = 16`, `queued_flags = [0..0]`):
   - **Mandatory companion to `0x05C6`:** `0x05C6` sets `+0x108` (`game_map_id`) while **only `0x05E3` sets `+0x10c` (`current_match_type = 1`)** and clears the active queue entry (`MatchingLeaveQueue`)! Without `0x05E3(current_match_type = 1)`, `MatchingGameLib.LeaveGame()`, `CanVoteSurrender()`, and `CanLookForReplacements()` all fail because `+0x10c` remains `16` `[code]`!

### 6.2 Phase B — World Transfer & `MatchEntered` (`0x00AD` .. `0x05BF`) `[code][table]`

Save the player's current open-world `(world_id, position, yaw)` on the server (for restoring on `LeaveGame` / exit), cancel any active underwater breath-drain / hazard timers, dismount any active mount/vehicle, and reset the player's server-side movement state (`mode = 0` `Land`, `state = 0x00000101` `Stationary | Grounded`, `platform_id = 0`, zero velocity/move/pitch) **before** serializing `0x0262` (see [map-transfers.md](map-transfers.md) for why mismatched `0x00AD`/`0x0262` coordinates or carried-over underwater state causes a grey void or stuck swim mode), then execute the world-entry sequence ([_WORLD-ENTRY.md](../protocol/_WORLD-ENTRY.md)):

1. **[0x00AD WorldEntryPrepare](../protocol/0x00AD-WorldEntryPrepare.md)** (`world_id`, `position`, `orientation` — e.g. `World 3173` `WL2 48284` `(-29439.25, -775.67, -29386.15)` for Protogames Academy, `World 382` `WL2 1275` `(15.76, 8.94, -5.27)` for Stormtalon's Lair, or `World 1336` `WL2 18557` `(61.21, -854.33, 84.63)` for Ruins of Kel Voreth `[table]`).
2. **[0x0171 PlayerPhaseMasks](../protocol/0x0171-PlayerPhaseMasks.md)** (`{1, 1}`) + **[0x00F1 WorldSettings](../protocol/0x00F1-WorldSettings.md)** (`difficulty = 0` Normal / `1` Veteran, `prime_level = 0`, `flags = 0x01`, `movement_send_interval_ms = 100`):
   - **Double requirement on `0x00F1`:** sets `world + 0x6420 = 1` (unblocking client `0x00F2 WorldLoaded`) **and** sets `world + 0x6424 = difficulty` (required by `PublicEvent:ShouldShowMedalsUI()` `FUN_14068be30` — see §7.2!) `[code]`.
3. **[0x0262 RegisterWorldUnit](../protocol/0x0262-RegisterWorldUnit.md)** for:
   - The human player (`unit_kind = 20` `Player`), with `entries_98` containing `SetTime(spawn_server_time_ms)`, **`SetPosition(dungeon_spawn, blend = 0)` matching `0x00AD` exactly** (because `0x019B` `FUN_1403b5ad0` overwrites the `world + 0x7260` 3D chunk-streaming center with `player + 0x11e0`; leaving `{0, 0, 0}` or pre-teleport open-world underwater coordinates points `world + 0x7260` outside `World.chunkBounds00..03`, causing `FUN_140368740` to vacuously return `1` on an empty chunk list and open onto a grey void!), `SetRotation({yaw, 0.0f, 0.0f}, blend = 0)`, `SetVelocity({0, 0, 0}, 0)`, `SetMove({0, 0, 0}, 0)`, `SetState(0x00000101)`, and `SetMode(0)` (`Land`), followed by **[0x019B AssignLocalPlayer](../protocol/0x019B-AssignLocalPlayer.md)**, **[0x01A0 AbilityBook](../protocol/0x01A0-AbilityBook.md)** + **[0x0111 ItemAdd](../protocol/0x0111-ItemAdd.md)** (`location = 4, reason = 49` for all active LAS/mount abilities **plus** unlocked class active innate `Spell4Base` IDs) + **[0x019F StanceChanged](../protocol/0x019F-StanceChanged.md)** (`{current_stance_index}`, restoring `GCBar 2` `R` button; **never** re-send `0x025E` — see [ui-lifecycle.md](ui-lifecycle.md)), and **[0x0636 SetControlledUnit](../protocol/0x0636-SetControlledUnit.md)** (`unit_id = player_unit_id`) `[code][table][lua]`.
   - All **4 bots** (`unit_kind = 20` `Player`, matching `(realm_id, character_id)` from `0x0427`) at entrance spawn offsets, plus initial AOI dungeon creatures/props.
   - If the player (or any bot) is rallied/mentored to the dungeon's level, send **[0x0938 UnitStatInteger](../protocol/0x0938-UnitStatInteger.md)** (`stat = 11` `EffectiveLevel`) on the `CUnit` and match `effective_level` in `0x0466` `[code]`.
4. Client finishes loading terrain/assets and sends **[0x00F2 WorldLoaded](../protocol/0x00F2-WorldLoaded.md)** -> server replies with **[0x0061 WorldEntered](../protocol/0x0061-WorldEntered.md)**.
5. **[0x05BF MatchEntered](../protocol/0x05BF-MatchEntered.md)** (`game_map_id`):
   - Sets `DAT_140c65b98 + 0x108 = game_map_id` and **`+0x150 = 1`** (`MatchingGameLib.IsInGameInstance() == true`), firing `MatchEntered` `[code]`.
6. **[0x0112 PublicEventJoin](../protocol/0x0112-PublicEventJoin.md)** + **[0x0135 PublicEventAuxValueUpdate](../protocol/0x0135-PublicEventAuxValueUpdate.md)** (`count = 5`) — activates the dungeon's Public Event HUD (§7.1).

### 6.3 Re-Entry (`0x0606` vs `0x0411`) & Walk-In Portals (`0x0164` / `0x0163`) `[code][lua]`

- **Returning to a Matchmade Dungeon (`0x0606 TransferIntoMatch`):** If the player temporarily leaves the dungeon map without leaving the matchmade group (receiving `0x05C0 MatchExited` so `+0x150 == 0` while `+0x108 != 0` and `+0x10c == 1`), `GroupDisplayOptions.lua` shows **"Teleport Into Match"** (`MatchingGameLib.TransferIntoMatch` `FUN_14076ac30`), which checks `DAT_140b51560[matchType].behavior_flags & 0x001` and sends [0x0606 TransferIntoMatch](../protocol/0x0606-TransferIntoMatch.md) -> server runs §6.2 (`0x00AD` .. `0x05BF` + `0x0467(in_group_instance = 1)`).
- **Teleporting to a Walk-In Group Instance (`0x0411 GroupGotoInstance`):** For non-matchmade open-world groups (`group.flags & 0x0001 != 0`), `GroupLib.GotoGroupInstance()` (`FUN_140744610`) checks `CanGotoGroupInstance()` (`self.in_group_instance == 0` and `self.world_id` valid in `0x0467`) and sends [0x0411 GroupGotoInstance](../protocol/0x0411-GroupGotoInstance.md) (`group_id`).
- **Walk-In Instance Portals (`IP 170`, `IP 13`, `IP 26`):** Interacting with a world portal sends `0x039cce0` interact; when difficulty/scaling options apply, server sends [0x0164 InstanceSettingsDialog](../protocol/0x0164-InstanceSettingsDialog.md) (`InstanceSettings.lua`), client replies with [0x0163 SelectInstanceSettings](../protocol/0x0163-SelectInstanceSettings.md) (closed via [0x00D2 CloseInstanceSettings](../protocol/0x00D2-CloseInstanceSettings.md), or rejected via [0x0158 ShowInstanceRestrictedDialog](../protocol/0x0158-ShowInstanceRestrictedDialog.md)), and server runs the `0x00AD` world transfer (without `0x05C6`/`0x05BF` since it is not a matchmade game) `[code][lua]`.

---

## 7. In-Instance UI, Dungeon Medals (`PublicEventStatSet`), Death & Replacements `[code][table][lua]`

### 7.1 `0x0112 PublicEventJoin` & Turnstile Participant Scaling (`0x0135`) `[code][table]`

Immediately after `0x0061` / `0x05BF`, send:

1. **[0x0112 PublicEventJoin](../protocol/0x0112-PublicEventJoin.md)** for the dungeon's root `PublicEvent.tbl` row (`PE 667`, `PE 145`, or `PE 161`):
   - `joined_team_id = 1` (`Public Team` — **never `0`**, or `GetDescription`/`GetMyStats`/`0x00D6` fail), `world_zone_id` (`4505` / `271` / `1329`).
   - `reward_type = 4` (`PublicEventRewardType_Nightmare`, or `3` `Completion` — any non-zero `1..5` satisfies `PublicEventStats.lua:972`), `reward_thresholds = [bronze_pts, silver_pts, gold_pts]`.
   - Before the run starts (e.g. while waiting on the start button `PEO 4341` in `PE 667` or entrance barrier), set **`elapsed_time_ms = 0, timer_paused = 1`**. Once the group starts the run, send **[0x0136 PublicEventTimerUpdate](../protocol/0x0136-PublicEventTimerUpdate.md)** (`elapsed_time_ms = 1`, `timer_paused = 0`).
   - Populate `objectives[]` with active Stage-1 `PublicEventObjectiveEntry` rows (plus active run-wide `Challenge` / `Timer Bonus` objectives; for `ParticipantsInTriggerVolume` `type == 6` objectives with `tbl.count == 0` like `PEO 540` in `PE 145` or `PEO 4343/4490..4494` in `PE 667`, send `state.count = players_in_volume` and `state.required_count = 5` because `0x0135` scales `Turnstile` `type == 19` only; note objectives with `publicEventObjectiveFlags & 0x0200` like `PEO 842` have `IsHidden() == true` in Build 16042).
2. **[0x0135 PublicEventAuxValueUpdate](../protocol/0x0135-PublicEventAuxValueUpdate.md)** (`public_event_id`, **`aux_value = 5`**):
   - Writes `5` (1 human + 4 bots) to `event + 0xe8` (`joined_team_participant_count`).
   - `Turnstile` objectives (`type == 19`, e.g. `PEO 4500`/`4501` teleporter gates in `PE 667`) multiply `count` by `max(1, event + 0xe8)` (`FUN_1405f7a10`) — **bot movement AI must follow the human onto turnstile/gather volumes** so the server increments `0x0134` `count` up to `5` `[code][table]`!

### 7.2 `DungeonMedals.lua` vs `Protogames.lua` & Live `PublicEventStatSet` Updates `[code][table][lua]`

1. **`ShouldShowMedalsUI()` Difficulty Gate (`FUN_14068be30`) `[code][table]`:**
   - `FUN_14068be30` checks `*(int *)(world + 0x6424)` (set by `0x00F1 WorldSettings.difficulty`):
     - When `difficulty == 0` (**Normal**): returns `(PublicEvent.publicEventFlags & 0x1000) != 0`.
     - When `difficulty == 1` (**Veteran/Prime**): returns `(PublicEvent.publicEventFlags & 0x2000) != 0`.
     - When `difficulty == 2` (`0x00F1` missing): returns **`false`**!
   - Therefore:
     - **`PE 145` (*Stormtalon's Lair*) & `PE 161` (*Ruins of Kel Voreth*)** have `publicEventFlags = 0x3004` (`0x1000 | 0x2000 | 0x0004`) -> **`DungeonMedals.lua` is SHOWN on both Normal and Veteran!**
     - **`PE 667` (*Protogames Academy*)** has `publicEventFlags = 0x2004` (`0x1000` clear, `0x2000` set) -> **`DungeonMedals.lua` is HIDDEN on Normal L10 tutorial runs** (which use `Protogames.lua` + `PublicEventTracker.lua`) and shown only on Veteran/Ultimate (`difficulty == 1`) `[code][table][lua]`!
2. **How `DungeonMedals.lua` Updates Live Points (`0x0137` / `0x013B`, NOT `0x0130`!) `[code][lua]`:**
   - `DungeonMedals.lua` hides `wndMain` while `peMatch:GetElapsedTime() == 0` (until `0x0136` unpauses the timer with `elapsed_time_ms > 0`).
   - `DungeonMedals.lua` listens to **`PublicEventStatsUpdate`** — fired **only** by **[0x0137 PublicEventSelfStatsUpdate](../protocol/0x0137-PublicEventSelfStatsUpdate.md)** (`FUN_1405f3b60`) and **[0x013B PublicEventSingleStatUpdate](../protocol/0x013B-PublicEventSingleStatUpdate.md)** (`FUN_1405f3bd0`) — and reads **`peMatch:GetStat(PublicEvent.PublicEventStatType.MedalPoints)`** (`FUN_14068bd60`, personal stat slot `13` at `event + 0xec + 13 * 4`)!
   - Whenever the party completes an objective with `medalPointValue > 0`, the server **must** push `0x013B` (`stat_type = 13` `MedalPoints`, `new_total`) or `0x0137` (with bit `13` `0x2000` set in `PublicEventStatSet.stat_bitmask`) so `DungeonMedals.lua` advances the Bronze/Silver/Gold bar `[code][lua]`!
3. **Live Scoreboard (`0x06FA` -> `0x0130 PublicEventLiveStatsUpdate`) `[code][lua]`:**
   - Opening the live scoreboard (`PublicEventStats.lua`) calls `pe:RequestScoreboard(true)` ([0x06FA](../protocol/0x06FA-PublicEventRequestScoreboard.md)).
   - Server responds with [0x0130 PublicEventLiveStatsUpdate](../protocol/0x0130-PublicEventLiveStatsUpdate.md) containing `teams[1]` (`team_id = 1`) and **`participants[5]`** (the human + all 4 bots, each with `name`, `class_id`, `faction_id`, `team_id = 1`, and `PublicEventStatSet` tracking `Damage=0`, `Kills=3`, `Deaths=4`, `Healed=5`, `MedalPoints=13`, and custom stats `200..205`) `[code][lua]`.

### 7.3 Phase-1 Dungeon Objectives & Medal Point Budgets (`PublicEventObjective.tbl`) `[table]`

| Dungeon (`PublicEvent`) | Main Boss & Gate Stages (`cat = 0`) | Optional & Path Objectives (`cat = 1, 2`) | Challenge & Timer Bonus Objectives (`cat = 3` / `ty = 25`) | Max Table `medalPointValue` Sum |
|---|---|---|---|---|
| **Protogames Academy (`PE 667`, `World 3173`)** | `4341` Start Button (`0`) -> `4490` Gather -> `4342` Interrupt Boss `C2 67475` (`500`) -> `4343/4491..4494` Gather -> `4496` `C2 67594` (`500`) -> `4495` `C2 67663` (`750`) -> `4500/4501` Turnstile (`ty=19`) -> `4497` `C2 67668` (`500`) -> `4498` `C2 67757` (`500`) -> `4499` `C2 68096` (`750`) -> `4345` Meet `C2 67504` -> `4346` Final Boss `C2 67944` (`500`) | *(None on Normal)* | Normal challenges (`0` pts): `4437`, `4438`, `4439`, `4487`, `4517`, `4518`, `4519`, `5156` *Deathless*, `5181` *Rookie*; Vet challenges: `4436` *Immortal* (`3,500`), `4960` *23m Timer* (`2,500`), `4930..4936` (`7 x 500 = 3,500`) | `4,000` (Normal main) / `13,500` (all rows) |
| **Stormtalon's Lair (`PE 145`, `World 382`)** | `539` Pell Rush (`12` kills, `0`) + `540` High Priest (`0`) -> **`312` Blade-Wind the Invoker** (`500`) -> **`313` Aethros** (`500`) -> **`314` Stormtalon** (`500`); **`3201` 40m Timer Bonus** (`ty=25`, `2,500`) | **`5343` Kill Enemies** (`cnt=18`, `fl=0x4005` `%` bar, **`2,000`**); `464` Prisoners (`375`), `554` Stems (`375`), `556` Breeze-Binder (`500`), `557` Pell (`375`), `561` Grenades (`375`), `562` Totems (`375`), `828` Drift-Catcher (`500`), `555/558/559/4867` (`0`) | `842` *Deathless* (`0`), `843` *15m Pell Speed Kill* (`400`), `844` *Tornado Chasing* (`400`), `2380` *Stormchaser* (`400`), `2381` *Swift Sweeper* (`400`), `2382` *Lightning Reflexes* (`400`), `5177` *Rookie* (`0`) | `10,875` (`4,000` main+timer + `2,000` mob `%` + `2,875` opt + `2,000` chal) |
| **Ruins of Kel Voreth (`PE 161`, `World 1336`)** | `445` Blood Pit (`3` kills, `0`) -> **`444` Grond the Corpsemaker** (`500`) -> **`446` Slavemaster Drokk** (`500`) -> **`449` Forgemaster Trogun** (`ty=9`, `500`); **`3202` 40m Timer Bonus** (`ty=25`, `2,500`) | **`5344` Kill Enemies** (`cnt=18`, `fl=0x4005` `%` bar, **`2,000`**); `447` (`375`), `448` (`375`), `450` (`375`), `451` (`375`), `453` Gurka (`500`), `456` (`375`), `461` (`375`); `cat=2` Path: `457` Settler Health Station (`0`) | `845` *Deathless* (`0`), `846` *10m Osun Kill* (`400`), `847` *Dodging the Defense* (`400`), `975` *Bone-Dancing* (`400`), `976` *Sky Is Falling* (`400`), `977` *Trogun Man!* (`400`), `5178` *Rookie* (`0`) | `10,750` (`4,000` main+timer + `2,000` mob `%` + `2,750` opt + `2,000` chal) |

### 7.4 Boss Encounter Lock (`0x0555`) & Death / Holocrypt / Bot Combat Rez (`0x01B3`, `0x01AB`, `0x015A`, `0x015B`) `[code][lua]`

See [death-and-resurrection.md](death-and-resurrection.md) (§6) for full binary derivation:

1. **Encounter Start / End ([0x0555 InstanceSetBusy](../protocol/0x0555-InstanceSetBusy.md)) `[code][lua]`:**
   - Send `0x0555(is_busy = 1)` when a boss encounter starts and `0x0555(is_busy = 0)` on boss kill or full party wipe. `0x0555` writes `world + 0x1b84`, sets `world + 0x6f98 = 1` (locking gear/LAS swaps), and blocks living allies' `0x4d` out-of-combat corpse-resurrect callouts (`FUN_140609d70`). Because `death.lua` has no `InstanceSetBusy` listener, mid-pull **"Revive at Holocrypt"** grey-out in `EldanFrame` is controlled via `rez_options_mask` (`0x01B3` / `0x01AB`) `[code][lua]`.
2. **Player Death Inside an Instance ([0x01B3 PlayerControlState](../protocol/0x01B3-PlayerControlState.md) & [0x01AB ResurrectOptions](../protocol/0x01AB-ResurrectOptions.md)) `[code][lua]`:**
   - **Out of boss encounter (trash death or after wipe/kill, `world + 0x1b84 == 0`):** send `0x01B3` with `is_dead = 1`, **`rez_options_mask = 0x26`** (`Holocrypt = 0x02 | SpellCasterLocation = 0x04 | ExitInstance = 0x20`; or `0x22` until `0x015B` arrives). `death.lua` enables **"Revive at Holocrypt"** (sends [0x015A ResurrectRequest](../protocol/0x015A-ResurrectRequest.md) with `resurrection_type = 0x02` -> server revives player inside the dungeon at the entrance or latest unlocked boss holocrypt `WorldLocation2`) and **"Exit Instance"** (`resurrection_type = 0x20` -> `0x00AD` + `0x05C0` outside while preserving `primary_group` membership).
   - **During an active boss encounter (bots still fighting, `world + 0x1b84 == 1`):** send `0x01B3` with `is_dead = 1`, **`rez_options_mask = 0x20`** (`ExitInstance = 0x20` only, or **`0x24`** if a combat caster-rez `0x04` was cast on the player). **Omit `0x02` (`Holocrypt`)** while the boss is engaged so `EldanFrame` stays visible with **"Revive at Holocrypt"** greyed out! Once the bots finish the boss or wipe, send `0x0555(is_busy = 0)` + `0x01AB` (or `0x01B3`) with `option_flags = 0x26` `[code][lua]`.
   - **Bot Combat / Out-of-Combat Resurrection ([0x015B CasterResurrectedPlayer](../protocol/0x015B-CasterResurrectedPlayer.md)):** If a Healer bot casts a resurrection spell on the dead human player, send `0x015B` (`caster_unit_id`, setting `world + 0x1b88 = 1`) **and** set bit `0x04` (`bAcceptCasterRez`) in `0x01AB` / `0x01B3` -> `death.lua` enables **"Accept Resurrection"** (`0x015A(resurrection_type = 0x04)`) `[code][lua]`. (Keep `0x04` set in `world + 0x1b6c` when alive too so living players see the `0x4d` corpse-resurrect callout on dead allies.)

### 7.5 Vote Kick, Vote Disband & Looking for Replacements `[code][lua]`

- **Vote Kick (`0x05D1` -> `0x0614` -> `0x0617` -> `0x0616` -> `0x061A`):**
  - Requires **`primary_group.flags & 0x0008 != 0`** (`FUN_140769450`, `FUN_1405c13d0`) and target `!= self`.
  - Human calls `MatchingGameLib.InitiateVoteToKick(memberIdent)` -> sends [0x05D1 MatchVoteKickInitiate](../protocol/0x05D1-MatchVoteKickInitiate.md) (`target`).
  - Server starts poll via [0x0614 MatchVoteKickBegin](../protocol/0x0614-MatchVoteKickBegin.md) (`target`), bots auto-vote Yes (updating tallies via [0x0616 MatchVoteKickResult](../protocol/0x0616-MatchVoteKickResult.md); if a bot initiated, human votes via [0x0617 MatchCastVoteKick](../protocol/0x0617-MatchCastVoteKick.md)), and on pass server sends [0x061A MatchVoteKickSucceeded](../protocol/0x061A-MatchVoteKickSucceeded.md) + [0x0450 GroupMemberRemoved](../protocol/0x0450-GroupMemberRemoved.md) (`reason = 6` `VoteKicked`) + despawns the kicked bot's `CUnit` (`0x0355`) + `0x0135(count = 4)`! (Failures/cancels use [0x0612](../protocol/0x0612-MatchVoteKickFailed.md) / [0x060D](../protocol/0x060D-MatchVoteKickCanceled.md) or `0x05E1` codes `18..20, 24..25, 40..41, 46`.)
- **Looking for Replacements (`0x05D5` -> `0x05F2` -> `0x05C4` -> `0x0405` + `0x0604`):**
  - Once `member_count < 5`, because the human is `primary_group` leader, `CanLookForReplacements()` (`FUN_1405c1510`) becomes **`true`**!
  - Human clicks **Find Replacements** -> sends [0x05D5 LookForMatchReplacements](../protocol/0x05D5-LookForMatchReplacements.md). Server runs a quick role check (`0x05E3(role_check_match_type = 1)` + `0x05F1(1)` -> `0x05B2`), sends [0x05F2 MatchLookingForReplacements](../protocol/0x05F2-MatchLookingForReplacements.md) (`+0x14c = 1`), spawns/assigns a replacement bot (`0x05C4` backfill ready check -> [0x0405 GroupMemberAdded](../protocol/0x0405-GroupMemberAdded.md) with `member.flags = assigned_role_bit | 0x1000` [plus `0x0437` if any surviving member flexed roles] + `0x0598` + `0x0466` + `0x0467` + `0x0262` + `0x0135(count = 5)`), and closes replacement search with [0x0604 MatchStoppedLookingForReplacements](../protocol/0x0604-MatchStoppedLookingForReplacements.md) (`+0x14c = 0`)! (Human can cancel early via [0x0602](../protocol/0x0602-StopLookingForMatchReplacements.md).)
- **Vote to Disband / Surrender (`0x05D3` -> `0x0621` -> `0x0624` -> `0x0623` -> `0x061F`):**
  - Allowed on `MatchType` `{1, 2, 4, 8}` (`0x116` mask in `FUN_1407694b0` / `FUN_1405c1480`). Human sends [0x05D3 MatchVoteSurrenderInitiate](../protocol/0x05D3-MatchVoteSurrenderInitiate.md); server sends [0x0621](../protocol/0x0621-MatchVoteSurrenderBegin.md), bots vote Yes ([0x0623](../protocol/0x0623-MatchVoteSurrenderResult.md)), server concludes with [0x061F MatchVoteSurrenderEnd](../protocol/0x061F-MatchVoteSurrenderEnd.md) + `0x05E1(result = 35 Surrendered, update_code = 0)` + `0x042D(reason = 4 Disband)` + `0x00AD` exit teleport `[code]`.

---

## 8. Loot Drops & Need/Greed/Pass Roll Ordering (`0x07F2` .. `0x08A5`) `[code][table][lua]`

When a boss or chest drops an item at or above `primary_group.threshold_quality` under `NeedBeforeGreed` (`2`), **exact packet ordering is critical** because `0x08A2`, `0x08A3`, and `0x08A5` do **not** carry an `ItemRecord` on the wire — all three look up `loot_id` in `CLootManager` (`world + 0x7d90` `drop_map` `+0x20`)!

```mermaid
sequenceDiagram
    participant C as Human Client (lootMgr +0x20/+0x40)
    participant S as Server (+ 4 Bots)
    S->>C: 1. 0x07F2 LootList (loot_id, item, needs_roll=1, can_loot=0, time_left_ms=60000)
    Note over C: Inserts into drop_map (+0x20) & roll_set (+0x40)<br/>Fires LootRollUpdate -> NeedVsGreed.lua opens
    S->>C: 2a. 4x 0x08A2 LootRollChoiceNotice (loot_id, bot_ident, choice=0/1/2)
    Note over C: Resolves bot name in world+0x67e8 (NULL cb!)<br/>Logs LootRollSelected / LootRollPassed in chat
    C->>S: 2b. 0x015D LootRollChoice (owner_unit_id, loot_id, choice=0/1/2)
    S->>C: 2c. 0x08A2 LootRollChoiceNotice (loot_id, human_ident, choice)
    Note over C: roller == self -> FUN_1405ff370 removes from roll_set (+0x40)<br/>NeedVsGreed.lua closes; drop_map (+0x20) KEPT!
    S->>C: 3. 0x08A3 LootRollResult (loot_id, winner, rolls[] [+100 for Need])
    Note over C: Reads itemLoot from +0x20 & names from +0x67e8<br/>Fires LootRoll per roller + LootRollWon / LootRollAllPassed
    alt Human Won
        S->>C: 4a. 0x0111 ItemAdd (bag placement -> LootedItem UI)
        S->>C: 4b. 0x08A5 UnitDestroyedByEvent (loot_id, looter=human_unit_id)
    else Bot Won
        S->>C: 4a. 0x08A6 LootItemNotice (loot_id, item, looter=bot_unit_id -> GroupBagItemAdded)
        S->>C: 4b. 0x08A5 UnitDestroyedByEvent (loot_id, looter=bot_unit_id)
    else All 5 Passed (winner = {0,0,0})
        S->>C: 4. 0x089F LootItemLootable (loot_id -> sets can_loot=1 in +0x20; NO 0x08A5!)
    end
    Note over C: 0x08A5 calls FUN_1405fefc0 -> DELETES loot_id from +0x20<br/>and plays vacuum fly-to-winner visual!
```

### Mandatory Loot Roll Invariants `[code][table][lua]`

1. **`0x08A3` MUST precede `0x08A5` (and `0x08A1`) `[code]`:**
   - `0x08A2` (when `roller == self`) and `0x08A3` call `FUN_1405ff370`, which removes `loot_id` **only** from `roll_set` (`+0x40`) and `master_map` (`+0x60`), keeping `drop_map` (`+0x20`) alive.
   - **[0x08A5 UnitDestroyedByEvent](../protocol/0x08A5-UnitDestroyedByEvent.md)** (`FUN_1403db050`) calls `FUN_140427d40` (`LootTakenBy`) and immediately calls **`FUN_1405fefc0`**, which **permanently erases `loot_id` from `drop_map` (`+0x20`)** (and destroys any type-18 pinata `CUnit` with `unit_id == loot_id`)! Similarly, [0x08A1 LootOwnerCleared](../protocol/0x08A1-LootOwnerCleared.md) (`FUN_1405ff100`) erases all drops for `owner_unit_id` from `+0x20`.
   - Sending `0x08A5` or `0x08A1` *before* `0x08A3` causes `FUN_1403db610` (`0x08A3`) to find `NULL` in `drop_map`, firing `LootRoll` / `LootRollWon` with `itemLoot = nil`!
2. **`+100` Need-Roll Wire Encoding in `0x08A3` `[code][lua]`:**
   - In [0x015D](../protocol/0x015D-LootRollChoice.md) and [0x08A2](../protocol/0x08A2-LootRollChoiceNotice.md), `choice` is `0 = Need`, `1 = Greed`, `2 = Pass`.
   - In [0x08A3 LootRollResult](../protocol/0x08A3-LootRollResult.md) (`FUN_1403db610`), both `winner.roll` and `rolls[i].roll` encode **Greed rolls (`1..100`) directly as `1..100`** (`bNeed = false`) and **Need rolls (`1..100`) as `101..200` (`roll + 100`)** (`if (uVar5 > 100) { bNeed = true; uVar5 -= 100; }`)! Passers are omitted from `rolls[]` (their pass was already announced by `0x08A2(..., choice = 2)`).
3. **Bot Need-vs-Greed Eligibility Rule (`GameLib.IsNeedRollAllowed`, `FUN_14070cce0`) `[code][table]`:**
   - On the client, the Need button in `NeedVsGreed.lua` is enabled iff `FUN_14070cce0(world, item2_row)` returns `1`:
     1. `FUN_1403b4710` (class/proficiency equip check) returns `0` (equippable now) or `0x2a` (`42`, equippable once higher level — wrong class or unlearned weapon/armor proficiency returns `false`!).
     2. If the item's kind flags (`item2 + 0x154`, `Item2Type | Item2Category | Item2Family` flags) have `0x400` and its slot flags (`item2 + 0x180`) are not `0`, and the `ItemProficiency.bitMask` of its category's `itemProficiencyId` (`+0x19c`) intersects **`GF 1036` (`{2 = Heavy, 4 = Medium, 8 = Light}`**, `ItemProficiency` rows 2..4, `localizedTextIdString` 15118..15120 "Heavy / Medium / Light Armor"), the weights are tried in that order: one the item has allows the roll, one the character has (`world + 0x1b40`) that the item lacks refuses it. So the item's armor weight **must be the character's heaviest armor weight** (so Heavy-armor Warriors/Engineers cannot Need on Medium/Light armor, and Medium-armor Medics/Stalkers cannot Need on Light armor!).
   - Server bot AI should apply this exact check (and optionally yield or roll Greed/Pass according to server bot loot policy `[unproven]`) so bots never roll Need on items a player of their class could not Need!
4. **Bot Win Notification (`0x08A6` + `0x08A5`) `[code][lua]`:**
   - When a **bot** wins, [0x08A6 LootItemNotice](../protocol/0x08A6-LootItemNotice.md) (`FUN_1403db1f0`) ignores `looter_unit_id == local_player_unit_id` and otherwise fires `GroupBagItemAdded` with `nUnitIdLooter = msg.looter_unit_id`, which `LootNotifications.lua` resolves via `GameLib.GetUnitById(nUnitIdLooter)`! Because the bot is spawned in AOI as `unit_kind = 20` (§3), `LootNotifications.lua` cleanly displays the party loot toast before `0x08A5` plays the fly-to-bot vacuum effect `[code][lua]`.
5. **Master Loot (`0x07F2` `eligible[]` -> `0x00B5` -> `0x08A3` `roll = 0xFFFFFFFF`) `[code]`:**
   - Setting `eligible[]` non-empty in `0x07F2` populates `master_map` (`+0x60`) and fires `MasterLootUpdate` (`MasterLoot.lua`). Assigning via [0x00B5 LootMasterAssign](../protocol/0x00B5-LootMasterAssign.md) resolves with `0x08A3` (`winner = assignee`, `winner.roll = 0xFFFFFFFF` -> `LootAssigned`), followed by `0x0111`/`0x08A6` + `0x08A5` `[code]`.

---

## 9. Dungeon Completion, Leave / Exit Instance & Re-Queue `[code][table][lua]`

### 9.1 Dungeon Completion Sequence (`0x00D6` + `0x05BE`) `[code][table][lua]`

When the final boss (`PEO 4346` in `PE 667`, `PEO 314` *Destroy Stormtalon* in `PE 145`, or `PEO 449` *Defeat Forgemaster Trogun* in `PE 161`) is defeated:

1. **[0x0555 InstanceSetBusy](../protocol/0x0555-InstanceSetBusy.md)** (`busy = 0`) + revive/unlock `0x01B3` (`rez_options_mask = 0x24`) if the human died during the kill.
2. **[0x00D6 PublicEventEnd](../protocol/0x00D6-PublicEventEnd.md)**:
   - **`result = 1` (`PublicEventParticipantRemoveReason_CompleteSuccess` — NOT `2`, which `PublicEventTracker.lua:824` treats as `CompleteFailure`!)**, `elapsed_time_ms`, `reward_tier` (`0..3`: `None`, `Bronze`, `Silver`, `Gold`), `reward_type = 4` (`Nightmare`, or `3` `Completion` — must be `!= 0`), `reward_thresholds[3]`.
   - `self_stats`: human's final `PublicEventStatSet` (populate at least `Damage=0`, `Deaths=4`, `Healed=5`, `MedalPoints=13`).
   - **`participants[5]` (MUST include human + all 4 bots, each with `team_id = 1`!):** `FUN_1405f0f90` drops any participant row whose `team_id` is `0` (`PublicEventTeam.tbl` lookup), and `PublicEventStats.lua` `BuildAdventuresSummary` compares `self_stats` (`nDeaths`, `nDamage`, `nHealed`, `arCustomStats`) against `participants[]` to award party superlatives and render the 5-player summary screen `[code][lua]`!
   - **`objectives[]` (`PublicEventObjectiveOutcome[]`):** **must** include all non-hidden (`!(flags & 0x0200)`) `Optional` (`cat == 1`) and `Challenge` (`cat == 3`) objectives with `status = 2` (`Succeeded`) or `3` (`Failed`) so `PublicEventStats.lua` `BuildDungeonMedalScreen` populates the Passed/Failed medal breakdown `[code][lua]`!
3. **Random Queue Bonus Payout (if queued via `0x05F8` / `0x05F9`):** grant `MatchingRandomReward.tbl` row `2` (*Lesser Dungeon Delver's Cache* `Item2 92289` via `0x0111`, `25g` / scaled coin via [0x00DD](../protocol/0x00DD-LootCurrencyNotice.md), XP) `[table]`.
4. **[0x05BE MatchFinished](../protocol/0x05BE-MatchFinished.md)** (empty body):
   - Sets **`DAT_140c65b98 + 0x154 = 1`** (`MatchingGameLib.IsFinished() == true`) and fires `MatchFinished` `[code]`.
   - **Critical side effect:** `+0x154 == 1` unlocks `MatchMakingLib.Queue` and `MatchMakingLib.QueueAsGroup` while still inside the finished dungeon (`FUN_14076c830` lines 974/1023, `FUN_1405c2fd0` line 121)!

### 9.2 The Four Leave / Exit Instance Paths `[code][table][lua]`

| Trigger | Client Action & C2S Opcode | Required Server S2C Sequence & State Effect (`[code][lua]`) |
|---|---|---|
| **1. Leave Match (`MatchingGameLib.LeaveGame`)** — *"Leave Instance"* button in `MatchMaker.lua`, `GroupDisplayOptions.lua`, or `PublicEventStats.lua` | Sends **[0x05DA LeaveGame](../protocol/0x05DA-LeaveGame.md)** (gated on `+0x10c != 16`, `FUN_14076a9f0`). | Full match + instance-group teardown: send **[0x042D GroupLeft](../protocol/0x042D-GroupLeft.md)** (`instance_group_id`, **`reason = 3` `Left` — NEVER `reason = 2`!** Restores stowed `secondary_group` if any) -> **[0x05DC MatchLeft](../protocol/0x05DC-MatchLeft.md)** (resets `+0x108..+0x154`, `+0x10c = 16`, fires `MatchLeft`) -> **[0x05E3 QueueState](../protocol/0x05E3-QueueState.md)** (`update_code = 2, current_match_type = 16`) -> **[0x00AD WorldEntryPrepare](../protocol/0x00AD-WorldEntryPrepare.md)** back to saved pre-entry open-world coordinates (+ `0x05D9` deserter penalty only if abandoned before `0x05BE` `[unproven]` duration). |
| **2. Leave Instance Group (`GroupLib.LeaveGroup` / `/leave`)** while still standing inside the dungeon | Sends **[0x042B GroupLeave](../protocol/0x042B-GroupLeave.md)** (`instance_group_id`, `disband = 0`). | Player is removed from the group *before* leaving the map: send **`0x042D(instance_group_id, reason = 3)`** + **`0x05DC MatchLeft`** + **`0x05E3(current_match_type = 16)`** + **[0x0689 PendingWorldRemovalWarning](../protocol/0x0689-PendingWorldRemovalWarning.md)** (`remaining_ms = 30000`, `GF 1123 = 30,000 ms`)! `InstanceSettings.lua` shows the 30 s countdown with a *"Leave Now"* button sending **[0x057C LeavePendingRemovalInstance](../protocol/0x057C-LeavePendingRemovalInstance.md)**; on `0x057C` or 30 s expiry, teleport out via **`0x00AD`** (which auto-cancels the `world + 0x6768` timer and fires `PendingWorldRemovalCancel`). |
| **3. Dead *"Exit Instance"* Button** (`death.lua`) | Sends **[0x015A ResurrectRequest](../protocol/0x015A-ResurrectRequest.md)** (`choice = 0x20` `ExitInstance`). | Revive player and teleport to open world via **`0x00AD`** + `0x0467(in_group_instance = 0)` + **[0x05C0 MatchExited](../protocol/0x05C0-MatchExited.md)** (`+0x150 = 0`, **keeping `+0x108` and `+0x10c = 1` and keeping `instance_group` active** so the player can re-enter via `0x0606 TransferIntoMatch`!). |
| **4. Physical Exit Instance Portal** (`IP 188` in `3173`, `IP 14/41` in `382`, `IP 25/42` in `1336`) | Unit portal interact (`0x039cce0`). | Teleport to saved open-world return point (or dungeon exterior entrance) via **`0x00AD`** + `0x0467(in_group_instance = 0)` + **`0x05C0 MatchExited`** (player stays in `instance_group` until they call `LeaveGroup` / `LeaveGame`, or tear down with `0x05DC` + `0x042D(reason = 3)` if the match is finished and solo-with-bots). |

> **Critical `0x042D` Hazard:** Never send `reason = 2` (`Disconnected`) in [0x042D GroupLeft](../protocol/0x042D-GroupLeft.md) — `GroupDisplay.lua` indexes a nil string table entry on `reason == 2` and throws a Lua runtime error! Always use `reason = 3` (`Left`), `4` (`Disband`), `5` (`RemovedByServer`), or `6` (`VoteKicked`) `[lua]`.

### 9.3 Re-Queueing After `0x05BE MatchFinished` `[code]`

Once `0x05BE` sets `+0x154 = 1`:

1. **Chain-Queueing With the Same 4 Bots (`QueueAsGroup`):** Because the human was assigned `leader` of `instance_group` (§6.1) and the queued type's `behavior_flags & 0x100 != 0` (`Dungeon`: `0x50b`; also `8`, `14`, `15`, §2.1), `MatchMakingLib.CanQueueAsGroup()` (`FUN_14076b6e0`) and `DoesGroupMeetRequirements()` (`FUN_1405c2fd0`) both return **`true`** right inside the completed dungeon! Calling `QueueAsGroup` (`0x05F3`/`0x05F9`) runs §4.2 -> §5 -> §6 (`0x0427` updates/replaces the instance group and `0x00AD` transfers directly from the old dungeon world into the new dungeon instance).
2. **Solo Re-Queueing (`Queue`):** `FUN_14076c830` (`param_2 == 0`, line 975) likewise permits `0x05EF`/`0x05F8` while `+0x154 != 0`.

---

## 10. Proven vs. Server-Only (`[unproven]`) Summary

| Aspect | Status | Provenance / Server Guidance |
|---|---|---|
| `CMatchingManager`, `CGroupManager` 2-slot swap, `CLootManager`, `CCharacterNameCache` (`world+0x67e8`) | **Proven** | `[code]` Decompiled end-to-end (`FUN_1405bf1d0..FUN_1405c48e0`, `FUN_140602320`, `FUN_1405fe2f0..FUN_1405ff500`, `FUN_1403f82f0`/`590`). |
| `DAT_140b51560` per-`MatchType` `option_mask` & `behavior_flags`, class role masks, `GF 618`/`838`/`1036`/`1123`/`1128` | **Proven** | `[code][table]` Exact constants extracted from `WildStar64.exe` and `GameFormula.tbl` (the capability table re-read from `.rdata` 2026-12-17, §2.1). |
| Phase-1 dungeon/expedition/adventure catalog (`MGM 70`, `MGM 10`, `MGM 11` L25 note, `PE 667`/`145`/`161` objectives) | **Proven** | `[table]` Extracted from Build 16042 `.tbl` files. |
| Bot `unit_kind = 20` + `0x0598` name-cache seeding + `group.flags = 0x0008` + post-join `0x0466`/`0x0467` | **Proven** | `[code][lua]` Required by `FUN_140456960`, `FUN_1403db510`/`610` (`NULL` callback!), `FUN_140769450`, and `GroupDisplay.lua`. |
| Group frame & Content Finder role tags/icons (`GroupMember.flags` `0x0020`/`0x0040`/`0x0080` + `0x1000 bRoleLocked` in `0x0427`/`0x0405`/`0x0437`/`0x0408` vs `0x01`/`0x02`/`0x04` matchmaking `role_mask`) | **Proven** | `[code][table][lua]` `FUN_1406054d0` / `FUN_1400fafe0` (`0x140c39100`), `GroupDisplay.lua` (`"$1n (Tank/Healer/DPS)"` `0x6e52e..0x6e530`, `Group_RaidRoleLock` on `0x0437`), `RaidFrameBase.lua` (`sprRaid_Icon_Role*`). Whether retail touched open-world `member.flags` via `0x0437` during queue wait or normalized multi-bit `0x041A.role_mask` is `[unproven]`. |
| `DungeonMedals.lua` (`ShouldShowMedalsUI` `0x1000` Normal vs `0x2000` Vet + `0x0137`/`0x013B` personal `MedalPoints`) | **Proven** | `[code][table][lua]` `FUN_14068be30`, `DungeonMedals.lua`, `PublicEventStats.lua`. |
| Loot roll ordering (`0x07F2` -> `0x015D` -> `0x08A2` -> `0x08A3` [`+100` Need] **before** `0x08A5` / `0x08A1`) | **Proven** | `[code][lua]` `FUN_1405ff370` vs `FUN_1405fefc0` (`+0x20` deletion). |
| Exact retail Bronze / Silver / Gold `reward_thresholds[3]` per dungeon | **Server-only** | `[unproven]` Sent dynamically in `0x0112` & `0x00D6` (bounded by table `medalPointValue` sums: `10,875` STL, `10,750` KV; calibrate e.g. Bronze = completion `1,500`, Silver = `~6,000`, Gold = `~8,500+` + deathless/timer). |
| Deserter / ready-check decline cooldown duration (`0x05D9` / `0x0436`) | **Server-only** | `[unproven]` Client stores server-supplied `ms` (`0` = none; retail typically used 15 min deserter on early mid-dungeon abandon, `0` when queued with 4 bots or after `0x05BE`). |
| Bot AI combat tactics, turnstile pathing, and bot Need/Greed policy | **Server-only** | `[unproven]` Purely server-side AI; bots must obey `FUN_14070cce0` class/armor-tier Need rules and move onto `Turnstile` (`type == 19`) volumes. |
