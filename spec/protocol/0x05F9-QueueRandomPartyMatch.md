---
opcode: 0x05F9
name: QueueRandomPartyMatch
direction: C2S
client_functions:
  size: FUN_140098bf0
  write: FUN_140098c00
  sender: FUN_14076c830
  lua: FUN_14076c7d0
  uses: FUN_1405bf1d0, FUN_14073a3e0
status: derived
date: 2026-11-18
---

# 0x05F9 QueueRandomPartyMatch (C2S)

Queues the player's party as a group for a random match in a `MatchType` category (`MatchMakingLib.QueueAsGroup`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `match_type` | `MatchMakingLib.MatchType` (`0..15`) (`+0x00`) |
| 1 | 32 | u32 | `options` | Queue option mask (`+0x04`: `0x20` `bAsMercenary == true`, `0x40` `bAsMercenary == false`, `0x80` `bFindOthers == false`, `0x100` veteran random entry; masked by `DAT_140b51560[match_type].+0x08`) |
| 2 | 32 | u32 | `roles` | Leader role bitmask from `tQueueOptions.arRoles` (`+0x08`: `0x01` `Tank`, `0x02` `Healer`, `0x04` `DPS`) |

Shares codec `FUN_140098c00` and `options` assembly with [0x05F8](0x05F8-QueueRandomMatch.md). `MatchMakingLib.QueueAsGroup` (`FUN_14076c7d0` -> `FUN_14076c830(L, 1)`) requires local party leadership (`world+0x6c50`) and non-empty `roles` on `MatchType` `1` and `2`, then sends `0x05F9` (`0x14076cadc`) without adding a separate group bit to `options`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075692`, `FUN_140098bf0`, `FUN_140098c00`, `FUN_14076c830`, `FUN_1405bf1d0`) confirmed the `5 + 32 + 32` bit layout and updated the shared `options` bit provenance (`0x80` = `bFindOthers == false`; `0x100` from `MatchMakingEntry+0x04`) alongside [0x05F8](0x05F8-QueueRandomMatch.md). Kept `status: derived`.

## Sender

Built by `MatchMakingLib.Queue` / `QueueAsGroup` in `crates/lua/src/matching.rs`, following [group-finder.md](../rules/group-finder.md) §4.1 (the checks, the entry order and the result codes). `DAT_140b51560`'s `option_mask` per `MatchType` is in §2.1 (read from `.rdata` 2026-12-17; the earlier copy there was wrong for every type but `1`).
