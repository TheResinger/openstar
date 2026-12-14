---
opcode: 0x06B4
name: RefreshPath
direction: S2C
client_functions:
  read: FUN_14007d8e0
  dispatcher: 0x1403ecc74
  handler: FUN_14056e380
  uses: FUN_14056e480, FUN_140575dd0
status: verified
date: 2026-11-18
---

# 0x06B4 RefreshPath (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 0 | - | (empty) | Empty 0-bit message body (`FUN_14007d8e0`) `[code]` |

World dispatch case `0x1403ecc74` requires a local player (`world+0x78 != 0`) and an initialized path manager (`DAT_140c65970 != 0`), then calls `FUN_14056e380(DAT_140c65970)` at `0x1403ecc8f` `[code]`. `FUN_14056e380` calls `FUN_14056e480`, destroys all loaded episode objects and clears the episode map at `path_mgr+0x38` (`0x14056e392–0x14056e413`), clears both Explorer clue maps at `path_mgr+0x80` and `path_mgr+0xA0` (`0x14056e414–0x14056e42b`), sets `world+0x6f98 = 1`, calls `FUN_140575dd0` when `DAT_140c65b78 != 0`, and emits Lua event `PlayerPathRefresh` (`0x140afbf40`) `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071c91`, `FUN_14007d8e0`, `0x1403ecc74`, `FUN_14056e380`) matched the 0-bit body and added the previously omitted handler `FUN_14056e380` (`PlayerPathRefresh`). Promoted `status` from `partial` to `verified`.
