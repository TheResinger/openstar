---
opcode: 0x05DF
name: QueueJoined
direction: S2C
client_functions:
  read: FUN_1400995f0
  sub_read: FUN_1400988f0, FUN_1400989d0
  dispatcher: 0x1403ef8e6
  handler: FUN_1405c0b80
  uses: FUN_14076c380, FUN_14073a9c0, FUN_14073b8f0, FUN_14073c150, FUN_1405bed30
status: derived
date: 2026-11-18
---

# 0x05DF QueueJoined (S2C)

Populates or refreshes a queued matchmaking entry and notifies the UI.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | MatchQueueTarget | `target` | Queued map/type selection and option mask (`+0x00..+0x17`, `FUN_1400988f0`; see [MatchQueueTarget](_STRUCTS.md#matchqueuetarget)) |
| 1 | struct | MatchQueueJoinState | `join_state` | Queue category key, group flag, elapsed time, and wait estimate (`+0x18..+0x27`, `FUN_1400989d0`; see [MatchQueueJoinState](_STRUCTS.md#matchqueuejoinstate)) |
| 2 | 32 | u32 | `roles` | Queued role bitmask stored at `entry+0x4c` (`+0x28`: `0x01` `Tank`, `0x02` `Healer`, `0x04` `DPS`, read by `MatchMakingEntry:GetQueuedRoles` `FUN_14073c150`) |

`FUN_1405c0b80` (`0x1403ef8e6`) keys the local queue entry in `mgr+0x48` by `join_state.match_type` (`+0x18`, leaving `target.match_type` at `+0x00` unread), replaces `entry+0x28` with `target.game_map_ids`, stores `target.game_type_id` at `entry+0x38` (resolved via `FUN_140214e00` `MatchingGameType.tbl` in `GetQueuedEntries` `FUN_14076c380`), copies `target.options` to `entry+0x40`, sets `entry+0x44 = now - join_state.queued_ms` (`GetTimeInQueue` `FUN_14073b8f0`), sets `entry+0x48 = join_state.average_wait_ms` (`GetAverageWaitTime` `FUN_14073a9c0`, scaled by `0.001`), and sets `entry+0x4c = roles` (`GetQueuedRoles` `FUN_14073c150` at `0x14073c1fb`).

If the entry is already marked as the distinguished active match (`entry+0x3c != 0`), `FUN_1405c0b80` returns early (`0x1405c0c7d`). Otherwise it clears `mgr+0xa4` (`role_check_active`), ORs `0x04` (the group-queued flag read by `IsQueuedAsGroup` `FUN_1405bed30`) into `entry+0x40` when `join_state.as_group != 0` (`0x1405c0d8d–0x1405c0d98`), posts LocalizedText `0x57e58`, and fires `MatchingJoinQueue(join_state.match_type)` (`0x1405c0dcf`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075c3c`, `FUN_1400995f0`, `FUN_1400988f0`, `FUN_1400989d0`, `FUN_1405c0b80`, `FUN_14073c150`) confirmed all wire widths and corrected two points in place: (1) `join_state.as_group` (`+0x1C`) **is** consumed by `FUN_1405c0b80` at `0x1405c0d8d` when `entry+0x3c == 0`, ORing `0x04` into `entry+0x40`; and (2) resolved the trailing `u32` at `+0x28` (`entry+0x4c`) as the `roles` bitmask read by `MatchMakingEntry:GetQueuedRoles` (`FUN_14073c150`). Kept `status: derived` because `target.match_type` (`+0x00`) is unread by `FUN_1405c0b80`.
