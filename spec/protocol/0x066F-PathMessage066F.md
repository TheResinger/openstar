---
opcode: 0x066F
name: PathMessage066F
direction: S2C
client_functions:
  read: FUN_14007a530
  dispatcher: 0x1403edb4b
  uses: FUN_140432960, FUN_14034bdd0
status: verified
date: 2026-11-18
---

# 0x066F PathMessage066F (S2C)

Notifies the client of a Settler hub reward milestone (`SettlerHubReward`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `hub_id` | `PathSettlerHub.tbl` row ID (`+0x00`) |

Inline dispatch branch `0x1403edb4b` resolves `hub_id` through `FUN_140432960` (`PathSettlerHub.tbl`), localizes `localizedTextIdRewardNotify` (`row+0x70` at `0x1403edb74` via `FUN_14034bdd0`), and fires `SettlerHubReward(text)` (`0x1403edb90`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c5ce`, `FUN_14007a530`, `0x1403edb4b`, `FUN_140432960`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `partial` to `verified`.
