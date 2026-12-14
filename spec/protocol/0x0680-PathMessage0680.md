---
opcode: 0x0680
name: PathMessage0680
direction: S2C
client_functions:
  read: FUN_14007a220
  dispatcher: 0x1403ecf5e
  uses: FUN_140683d30
status: verified
date: 2026-11-18
---

# 0x0680 PathMessage0680 (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `event_id` | `PathSoldierEvent.tbl` holdout event ID (`+0x00`) `[code][table]` |
| 1 | 32 | u32 | `build_credits` | Build credit balance (`+0x04` -> `status+0x68`) `[code]` |

The dispatcher requires a local player and an existing event
in mode 1 `[code]`. It replaces status `+0x68` with the supplied value at
`0x1403ecf8c`, then emits `UpdateSoldierBuild` with the event `[code]`.
The client binding `SoldierEvent:GetBuildCredits()`
(`FUN_140683d30`) resolves the same event and reads status `+0x68`
at `0x140683d85` `[code]`. This is the new total, not a delta `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c3ad`, `FUN_14007a220`, `0x1403ecf5e`) matched the fixed 46-bit (`14 + 32`) layout and inline handler field-for-field. Promoted `status` from `derived` to `verified`.
