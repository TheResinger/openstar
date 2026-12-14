---
opcode: 0x05D5
name: LookForMatchReplacements
direction: C2S
client_functions:
  size: FUN_14007d000
  write: FUN_14007d010
  sender: FUN_14076aa30
  uses: FUN_1405c1510
status: verified
date: 2026-11-18
---

# 0x05D5 LookForMatchReplacements (C2S)

Starts a matchmaking search for replacement members in an active match (`MatchingGameLib.LookForReplacements`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `role_mask` | Requested role bitmask (`+0x00`: `0x01` `Tank`, `0x02` `Healer`, `0x04` `DPS`, or `0` when unspecified) |

`FUN_14076aa30` checks `CanLookForReplacements` (`FUN_1405c1510`: requires no active search at `mgr+0x14c`, local group leadership, bit `0` of `DAT_140b51560[type].+0x04`, and group size below `MatchingGameType.teamSize`), ORs `1 << role` for any role arguments `< 3` (`0x14076ab2c–0x14076ab3b`; `MatchMaker.lua` calls it with no arguments, sending `0`), and sends `0x05D5` (`0x14076ab66`). The server reflects active search state via [0x05F2](0x05F2-MatchLookingForReplacements.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075926`, `FUN_14007d000`, `FUN_14007d010`, `FUN_14076aa30`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
