---
opcode: 0x05F8
name: QueueRandomMatch
direction: C2S
client_functions:
  size: FUN_140098bf0
  write: FUN_140098c00
  sender: FUN_14076c830
  lua: FUN_14076c770
  uses: FUN_1405bf1d0, FUN_14073a3e0
status: derived
date: 2026-11-18
---

# 0x05F8 QueueRandomMatch (C2S)

Queues the solo player for a random match in a `MatchType` category (`MatchMakingLib.Queue`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `match_type` | `MatchMakingLib.MatchType` (`0..15`) (`+0x00`) |
| 1 | 32 | u32 | `options` | Queue option mask (`+0x04`: `0x20` `bAsMercenary == true`, `0x40` `bAsMercenary == false`, `0x80` `bFindOthers == false`, `0x100` veteran random entry; masked by `DAT_140b51560[match_type].+0x08`) |
| 2 | 32 | u32 | `roles` | Selected role bitmask from `tQueueOptions.arRoles` (`+0x08`: `0x01` `Tank`, `0x02` `Healer`, `0x04` `DPS`) |

`FUN_14076c830` (`param_2 = 0`) takes the random branch (`0x14076c96a–0x14076cbe0`) when a `Game.MatchMakingEntry` has neither a `MatchingGameMap` pointer (`+0x10 == 0`) nor a `MatchingGameType` pointer (`+0x18 == 0`, constructed by `FUN_14073a3e0(L, match_type, is_veteran)`). In this branch, `local_res18` is loaded from `entry+0x04` (`is_veteran` at `0x14076c978`), overwriting `tQueueOptions.bVeteran`, and bit `0x80` is set when `tQueueOptions.bFindOthers == false` (`FUN_1405bf1d0` `0x1405bf54d`). Solo `MatchType` `1` (`Dungeon`) and `2` (`Adventure`) reject `roles == 0` locally (`MatchQueueResult` `6`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007565b`, `FUN_140098bf0`, `FUN_140098c00`, `FUN_14076c830`, `FUN_1405bf1d0`) confirmed the `5 + 32 + 32` bit layout (`match_type`, `options`, `roles`) and clarified `options` bit provenance in place (`0x80` = `bFindOthers == false`; `0x100` on random entries comes from `MatchMakingEntry+0x04` `is_veteran` rather than `tQueueOptions.bVeteran`). Kept `status: derived`.

## Sender

Built by `MatchMakingLib.Queue` / `QueueAsGroup` in `crates/lua/src/matching.rs`, following [group-finder.md](../rules/group-finder.md) §4.1 (the checks, the entry order and the result codes). `DAT_140b51560`'s `option_mask` per `MatchType` is in §2.1 (read from `.rdata` 2026-12-17; the earlier copy there was wrong for every type but `1`).
