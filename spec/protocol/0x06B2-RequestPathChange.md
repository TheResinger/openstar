---
opcode: 0x06B2
name: RequestPathChange
direction: C2S
client_functions:
  write: FUN_14008bc60
  size: FUN_14008bc50
  sender: FUN_14056f650
  send: FUN_1403f4900
status: verified
date: 2026-11-18
---

# 0x06B2 RequestPathChange (C2S)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `path_id` | Desired path index `0..3`: `0` `Soldier`, `1` `Settler`, `2` `Scientist`, `3` `Explorer`; see [0x06BC](0x06BC-PathInitialization.md) (`+0x00`) `[code]` |
| 1 | 1 | bool | `bypass_cooldown` | Request Service Token cooldown bypass (`+0x04`) `[code]` |

The change confirmation forwards its path and bypass values at
`0x1405221fb–0x140522201` `[code]`. The sender rejects a locked path locally
(165), and selecting the current path returns zero without a send `[code]`.
When the cooldown is active, a clear bypass bit returns 166; a set
bit enters the bypass affordability check at `0x14056f78b` `[code]`.
The stock PlayerPath.lua opens the service-token confirmation when
on cooldown `[lua]`. The actual send at `0x14056f757` stores the pending
path at manager `+0x120` and uses selector 3 (`FUN_1403f4900`) `[code]`. It returns 167 locally `[code]`.
See [0x06B3](0x06B3-PathChangeResult.md) for the server reply `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400716b4`, `FUN_14008bc60`, `FUN_14008bc50`, `FUN_14056f650`) matched the fixed 4-bit (`3 + 1`) layout and sender validation field-for-field. Promoted `status` from `derived` to `verified`.
