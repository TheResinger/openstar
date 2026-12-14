---
opcode: 0x06B3
name: PathChangeResult
direction: S2C
client_functions:
  read: FUN_14008d560
  dispatcher: 0x1403f121d
  handler: FUN_14056f800
status: verified
date: 2026-11-18
---

# 0x06B3 PathChangeResult (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | bits | `result` | Generic path-change result code (`+0x00`, `FUN_14006c090(..., 8)`: `0` success, `164` `PathChange_InsufficientFunds`, `165` `PathChange_NotUnlocked`, `166` `PathChange_OnCooldown`) `[code]` |

`FUN_14056f800` clears
the pending path selection at `path_mgr+0x120` to sentinel `4` **only on nonzero result** `[code]`.
Zero leaves the selection pending; this handler does not itself
change the active path or XP `[code]`. Both branches pass the code to Lua
`PathChangeResult` `[code]`. On zero, PlayerPath.lua closes the confirmation
overlay when it is open `[lua]`. On 167 it leaves it open; other nonzero
results select the mapped error text or the generic unknown error `[lua]`.
The native Lua enum entries at `0x140c2e1c0–0x140c2e1f0` are
164 `PathChange_InsufficientFunds`,
165 `PathChange_NotUnlocked`, 166 `PathChange_OnCooldown`,
and 167 `PathChange_Requested` `[code]`. Code 167 is also returned
locally by the request sender; that does not establish that
the server sends it `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071d24`, `FUN_14008d560`, `FUN_14056f800`) matched the fixed 8-bit layout and handler behavior field-for-field. Promoted `status` from `derived` to `verified`.
