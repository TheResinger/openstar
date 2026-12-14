---
opcode: 0x06BE
name: PathUnlockResult
direction: S2C
client_functions:
  read: FUN_14008d500
  dispatcher: 0x1403f11df
status: verified
date: 2026-11-18
---

# 0x06BE PathUnlockResult (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | bits | `result` | Generic path-unlock result code (`+0x00`, `FUN_14006c090(..., 8)`: `0` success, `162` `Path_AlreadyUnlocked`, `163` `Path_InsufficientFunds`) `[code]` |
| 1 | 4 | bits | `unlocked_path_mask` | Updated 4-bit unlocked path mask (`+0x04`, `FUN_14006be30(..., 4)` -> `mgr+0x0C` when `result == 0`) `[code]` |

When the result is zero, the dispatcher writes the mask to
path manager `+0x0c`, the same field as [0x06BC](0x06BC-PathInitialization.md) `[code]`. For every result
the client fires `PathUnlockResult` (`0x140afd108`) and supplies the error
code `[code]`. Native generic error labels include 162
`Path_AlreadyUnlocked`, 163 `Path_InsufficientFunds`, and
168 `PathUnlock_Requested` (entries at
`0x140c2e1a0–0x140c2e200`) `[code]`. The request sender may return
168 locally; this is not evidence of an S2C 168 result `[code]`.

On failure the client retains its previous mask `[code]`. PlayerPath.lua
uses this event to refresh the UI, and the event carries only the
result code `[lua]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071cf3`, `FUN_14008d500`, `0x1403f11df`) matched the fixed 12-bit (`8 + 4`) layout and inline handler field-for-field. Promoted `status` from `derived` to `verified`.
