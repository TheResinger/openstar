---
opcode: 0x0233
name: ClaimPendingItemGroup
direction: C2S
client_functions:
  size: FUN_14007ae30
  write: FUN_14007ae80
  sender: FUN_140006ba0
  uses: FUN_1400161d0, FUN_1404e4f70
status: derived
date: 2026-11-18
---

# 0x0233 ClaimPendingItemGroup (C2S)

Binds a pending/escrow account-item group (`mgr+0x38`) to the player's account so it can no longer be gifted or returned, either moving its `AccountItem`s into Bound Account Inventory (`mgr+0x68`) or applying account-wide entitlements/currencies directly. Wrapped inside C2S `0x038C` selector `0x13` (`19`) via `FUN_1400161d0`.

**Where in the flow:** pregame (`AccountServices.lua`) or in world (`AccountInventory.lua`): sent by `AccountItemLib.ClaimPendingItemGroup(identifier)` (`FUN_1404e4f70` -> `FUN_140006ba0`). Answered by S2C [0x097D AccountPendingItemGroupRemove](0x097D-AccountPendingItemGroupRemove.md) + S2C [0x0975 AccountItemAdd](0x0975-AccountItemAdd.md) (or [0x0967](0x0967-AccountCurrencyUpdate.md) / [0x0973](0x0973-AccountEntitlementUpdate.md)) + S2C [0x0970 AccountOperationResults](0x0970-AccountOperationResults.md) `{operation_type = 2 (ClaimPendingItemGroup), result_code = 0 (Ok)}`. See [_STORE.md](_STORE.md#6-post-purchase-account-inventory--claiming-flow).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `group_id` | `AccountPendingItemRecord.group_id` (`+0x00`, `FUN_140336040`, verified against `mgr+0x38` before sending) |

## Behaviour

- **`FUN_140006ba0(mgr, group_id)`:** verifies `group_id` matches an existing pending group in `mgr+0x38` (returning `0x80004005` otherwise) and sends `0x0233` on selector `19`.
- *(Note: `AccountItemLib.ClaimPendingSingleItem` exists in C++ for ungrouped `mgr+0x28`, but stock `AccountInventory.lua` only renders grouped `mgr+0x38` via `GetPendingAccountItemGroups` and always calls `ClaimPendingItemGroup` -> `0x0233`.)*

## Confidence and open questions

- **High confidence:** single-`wstring` layout (`FUN_14007ae30` / `FUN_14007ae80`), `mgr+0x38` validation in `FUN_140006ba0`, selector `19`, and `AccountInventory.lua` promise flow.
- **Unproven from client binary alone:** none.

## Evidence
