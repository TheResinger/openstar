---
opcode: 0x0974
name: AccountItemCooldownUpdate
direction: S2C
client_functions:
  read: FUN_14007a040
  dispatcher: FUN_140003fb0
  handler: FUN_1400061e0
status: derived
date: 2026-11-18
---

# 0x0974 AccountItemCooldownUpdate (S2C)

Sets or clears the remaining cooldown (`remaining_seconds`) for a single `AccountItemCooldownGroup.tbl` ID in `mgr+0x88`.

**Where in the flow:** in world: sent after C2S [0x0839 TakeAccountItem](0x0839-TakeAccountItem.md) redeems a bound `AccountItem` with `accountItemCooldownGroupId != 0`. See [_STORE.md](_STORE.md).

## Fields in wire order

Fixed 64 bits (`AccountItemCooldown` in [_STRUCTS.md](_STRUCTS.md#accountitemcooldown)):

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `cooldown_group_id` | `AccountItemCooldownGroup.tbl` ID (`+0x00`) |
| 1 | 32 | u32 | `remaining_seconds` | remaining seconds (`+0x04`; `0` removes the cooldown entry) |

## Behaviour

- **`FUN_1400061e0(mgr, msg)` (called from `FUN_140003fb0` at `0x140004260`):** updates or removes `cooldown_group_id` in `mgr+0x88` (`tick_ms + remaining_seconds * 1000`) and fires `"AccountInventoryUpdate"` + `"AccountItemUpdate"`.

## Confidence and open questions

- **High confidence:** 64-bit reader `FUN_14007a040` and handler `FUN_1400061e0`.
- **Unproven from client binary alone:** none.

## Evidence
