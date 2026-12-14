---
opcode: 0x0857
name: LearnTradeskillRequest
direction: C2S
client_functions:
  write: FUN_14007ec70
  size: FUN_14007d830
  sender: FUN_140593db0
  send: FUN_1403f4900
status: verified
date: 2026-11-18
---

# 0x0857 LearnTradeskillRequest (C2S)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `learn_tradeskill_id` | `TradeSkill.tbl` row ID to learn (`+0x00`) `[code][table]` |
| 1 | 32 | u32 | `drop_tradeskill_id` | `TradeSkill.tbl` row ID to swap out, or `0` for an open slot (`+0x04`) `[code][table]` |

`CraftingLib.LearnTradeskill(learn, drop)` (`FUN_140593db0`) reads arguments 1 and 2 at
`0x140593e0b` and `0x140593e20`, with a default of zero `[code]`. Before
sending, it checks the learned profession list for the requested learn
ID (comparison at `0x140593e49`) `[code]`. The send path stores the learn ID
at record `+0` and the drop ID at `+4` and calls `FUN_1403f4900` with
opcode `0x0857` `[code]`. The writer emits the two words in that order `[code]`.

TradeskillTrainer.lua passes only the learn ID for an unused slot,
and passes the profession selected for replacement as the second
argument for a swap `[lua]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140079b4a`, `FUN_14007ec70`, `FUN_14007d830`, `FUN_140593db0`) matched the fixed 64-bit (`32 + 32`) layout and sender behavior field-for-field. Promoted `status` from `derived` to `verified`.
