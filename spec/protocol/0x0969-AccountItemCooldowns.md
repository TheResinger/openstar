---
opcode: 0x0969
name: AccountItemCooldowns
direction: S2C
client_functions:
  read: FUN_140080710
  dispatcher: FUN_140003fb0
  handler: FUN_1400051c0
  uses: FUN_14007a040, FUN_1400061e0
status: derived
date: 2026-11-18
---

# 0x0969 AccountItemCooldowns (S2C)

Bulk login / world-entry snapshot of active `AccountItemCooldownGroup.tbl` timers (`mgr+0x88`) for repeatable bound `AccountItem`s.

**Where in the flow:** pregame or world entry: initializes cooldown deadlines checked when displaying bound items in `AccountInventory.lua`. Incremental updates arrive via S2C [0x0974 AccountItemCooldownUpdate](0x0974-AccountItemCooldownUpdate.md). See [_STORE.md](_STORE.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `AccountItemCooldown` entries (`+0x00`) |
| 1 | count x struct | AccountItemCooldown[count] | `cooldowns` | `{u32 cooldown_group_id, u32 remaining_seconds}` (`*(+0x08)`, `FUN_14007a040`; see [_STRUCTS.md](_STRUCTS.md#accountitemcooldown)) |

## Behaviour

- **`FUN_1400051c0(mgr, msg)`:** clears `mgr+0x88` (`count` `mgr+0x90`), converts each entry's `remaining_seconds` into a millisecond deadline `current_tick_ms + remaining_seconds * 1000` via `FUN_1400061e0`, and fires `"AccountInventoryUpdate"` + `"AccountItemUpdate"`.

## Confidence and open questions

- **High confidence:** exact reader `FUN_140080710` -> `FUN_14007a040` and millisecond deadline conversion in `FUN_1400051c0` / `FUN_1400061e0`.
- **Unproven from client binary alone:** none.

## Evidence
