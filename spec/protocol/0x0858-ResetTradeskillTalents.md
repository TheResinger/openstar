---
opcode: 0x0858
name: ResetTradeskillTalents
direction: C2S
client_functions:
  write: FUN_14007d010
  size: FUN_14007d000
  sender: FUN_14059acb0
  send: FUN_1403f4900
status: verified
date: 2026-11-18
---

# 0x0858 ResetTradeskillTalents (C2S)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `tradeskill_id` | `TradeSkill.tbl` row ID whose talents are reset (`+0x00`) `[code][table]` |

One `u32` tradeskill ID, copied from the Lua argument (`CraftingLib.ResetTradeskillTalents`) `[code]`. The native
sender `FUN_14059acb0` checks that the profession is active and
at least one of its ten selected talent slots is nonzero
(`0x14059ad52–0x14059ad74`), then sends via world selector 3 (`FUN_1403f4900`)
at `0x14059ad90` `[code]`. No cost or selection list is sent `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140079bb8`, `FUN_14007d010`, `FUN_14007d000`, `FUN_14059acb0`) matched the fixed 32-bit layout and sender validation field-for-field. Promoted `status` from `partial` to `verified`.
