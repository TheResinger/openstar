---
opcode: 0x06BD
name: RequestPathUnlock
direction: C2S
client_functions:
  write: FUN_14007edf0
  size: FUN_14007ede0
  sender: FUN_14056f550
  send: FUN_1403f4900
status: verified
date: 2026-11-18
---

# 0x06BD RequestPathUnlock (C2S)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `path_id` | Path index `0..3` to unlock; see [0x06BC](0x06BC-PathInitialization.md) (`+0x00`) `[code]` |

PlayerPath.lua supplies the selected path to the UnlockPath
confirmation `[lua]`. `FUN_14056f550` rejects indexes 4 and above,
returns 162 if the corresponding mask bit is already set, and
returns 163 if the player cannot afford `GameFormula` `2365`'s cost `[code][table]`.
Otherwise the sender writes the path index at `0x14056f62d` and
sends through selector 3 (`FUN_1403f4900`); its local result is 168 `[code]`.
The reply is [0x06BE](0x06BE-PathUnlockResult.md) `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007167d`, `FUN_14007edf0`, `FUN_14007ede0`, `FUN_14056f550`) matched the fixed 3-bit layout and sender validation field-for-field. Promoted `status` from `derived` to `verified`.
