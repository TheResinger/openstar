---
opcode: 0x0677
name: PathMessage0677
direction: S2C
client_functions:
  read: FUN_14007a3a0
  dispatcher: 0x1403eed97
  handler: FUN_1406122b0
  uses: FUN_140617470, FUN_1403e0020
status: verified
date: 2026-11-18
---

# 0x0677 PathMessage0677 (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `mission_id` | `PathMission.tbl` row ID (`+0x00`) `[code][table]` |
| 1 | 32 | u32 | `unit_id` | Target world unit ID (`+0x04`, resolved via `FUN_1403d90d0`) `[code]` |

The handler resolves the target and compares the mission ID with
the creature row's `+0x148` (`0x140612300–0x140612308`) `[code]`.
On a match it selects localized text from the mission row `+0x48` (`localizedTextIdSoldierOrders`),
then the fallback getter `FUN_140617470`, and finally text ID
`195005` (`0x2F9BD`) `[code][table]`. It attaches the resulting text to that unit
via `FUN_1403e0020` at `0x1406125b6` `[code]`. Text itself is not sent `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c4a2`, `FUN_14007a3a0`, `FUN_1406122b0`) matched the fixed 47-bit (`15 + 32`) layout and handler behavior field-for-field. Promoted `status` from `partial` to `verified`.
