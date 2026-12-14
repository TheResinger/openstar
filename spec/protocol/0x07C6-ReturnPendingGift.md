---
opcode: 0x07C6
name: ReturnPendingGift
direction: C2S
client_functions:
  size: FUN_14007ae30
  write: FUN_14007ae80
  sender: FUN_140006c50
  uses: FUN_1400161d0, FUN_1404e5000
status: derived
date: 2026-11-18
---

# 0x07C6 ReturnPendingGift (C2S)

Returns an unclaimed gifted escrow group (`mgr+0x38`, where `can_return_flag != 0`) back to the original gifter. Wrapped inside C2S `0x038C` selector `0x13` (`19`) via `FUN_1400161d0`.

**Where in the flow:** pregame or in world (`AccountInventory.lua`): sent by `AccountItemLib.ReturnPendingItemGroup(identifier)` (`FUN_1404e5000` -> `FUN_140006c50`). Answered by S2C [0x097D AccountPendingItemGroupRemove](0x097D-AccountPendingItemGroupRemove.md) + S2C [0x0970 AccountOperationResults](0x0970-AccountOperationResults.md) `{operation_type = 3 (ReturnPendingItemGroup), result_code = 0 (Ok)}`. See [_STORE.md](_STORE.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `group_id` | `AccountPendingItemRecord.group_id` (`+0x00`, `FUN_140336040`) |

## Behaviour

- **`FUN_140006c50(mgr, group_id)`:** verifies `group_id` exists in `mgr+0x38` and sends `0x07C6` on selector `19`.

## Confidence and open questions

- **High confidence:** single-`wstring` layout (`FUN_14007ae30` / `FUN_14007ae80`), `mgr+0x38` check in `FUN_140006c50`, and selector `19`.
- **Unproven from client binary alone:** none.

## Evidence
