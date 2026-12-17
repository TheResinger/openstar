---
opcode: 0x05F3
name: QueuePartyForMatch
direction: C2S
client_functions:
  size: FUN_140098a50
  write: FUN_140098a70
  sub_write: FUN_140098740
  sender: FUN_14076c830
  lua: FUN_14076c7d0
  uses: FUN_1405bf1d0, FUN_1405c48e0, FUN_1405c3360
status: derived
date: 2026-11-18
---

# 0x05F3 QueuePartyForMatch (C2S)

Queues the player's party as a group for specific `MatchingGameMap.tbl` maps or a `MatchingGameType.tbl` category (`MatchMakingLib.QueueAsGroup`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | MatchQueueTarget | `target` | Match type, selected map IDs / game-type ID, and option mask (`+0x00..+0x17`, `FUN_140098740`; see [MatchQueueTarget](_STRUCTS.md#matchqueuetarget)) |
| 1 | 32 | u32 | `roles` | Leader role bitmask from `tQueueOptions.arRoles` (`+0x18`: `0x01` `Tank`, `0x02` `Healer`, `0x04` `DPS`) |
| 2 | 32 | u32 | `prime_level` | Requested Prime tier (`tQueueOptions.nPrimeLevel` at most `FUN_1405c3360`: the lowest, over the queued maps, of the map's world's highest prime level when its game type's `MatchType` is `10..12`, `0` for any other map or without maps) (`+0x1c`) |

Shares codec `FUN_140098a70` and payload construction with [0x05EF](0x05EF-QueueForMatch.md). `MatchMakingLib.QueueAsGroup` (`FUN_14076c7d0`) invokes `FUN_14076c830(L, 1)`, which additionally requires a local party whose leader matches the local character (`world+0x6c50`) and sends `0x05F3` (`0x14076cf22`, `0x14076d11e`) without adding a separate group bit to `target.options`. As in `0x05EF`, `target.options` uses `0x20` (`bAsMercenary == true`) / `0x40` (`false`), `0x80` (`bFindOthers == false`), and `0x100` (`bVeteran == true`), masked by `DAT_140b51560[match_type].+0x08`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075624`, `FUN_140098a50`, `FUN_140098a70`, `FUN_140098740`, `FUN_14076c830`, `FUN_1405bf1d0`, `FUN_1405c3360`) confirmed the wire layout and updated the shared `target.options` (`0x80` = `bFindOthers == false`) and `prime_level` (`FUN_1405c3360`) details alongside [0x05EF](0x05EF-QueueForMatch.md). Kept `status: derived`.

## Sender

Built by `MatchMakingLib.Queue` / `QueueAsGroup` in `crates/lua/src/matching.rs`, following [group-finder.md](../rules/group-finder.md) §4.1 (the checks, the entry order and the result codes). `DAT_140b51560`'s `option_mask` per `MatchType` is in §2.1 (read from `.rdata` 2026-12-17; the earlier copy there was wrong for every type but `1`).
